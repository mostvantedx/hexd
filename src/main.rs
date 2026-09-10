use std::env;
use std::fs::File;
use std::io::{self, BufWriter, Read, Write};
use std::process::ExitCode;

const DEFAULT_WIDTH: usize = 16;
const MAX_WIDTH: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Cli {
    path: String,
    width: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Command {
    Dump(Cli),
    Help,
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(Command::Help) => {
            print!("{}", usage());
            ExitCode::SUCCESS
        }
        Ok(Command::Dump(cli)) => run(cli.path, cli.width),
        Err(message) => {
            eprintln!("hexd: {message}");
            eprintln!("{}", usage());
            ExitCode::from(2)
        }
    }
}

fn usage() -> &'static str {
    r#"usage: hexd <file> [--width N]

Print a hexadecimal dump with an ASCII gutter.

Options:
  --width N   Bytes per row, 1..=64 (default: 16)
  -h, --help  Show this message
"#
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    let mut path: Option<String> = None;
    let mut width = DEFAULT_WIDTH;
    let mut index = 0;

    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "-h" | "--help" => return Ok(Command::Help),
            "--width" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| "missing value for --width".to_string())?;
                width = parse_width(value)?;
            }
            _ if arg.starts_with("--width=") => {
                let value = &arg["--width=".len()..];
                width = parse_width(value)?;
            }
            _ if arg.starts_with('-') => return Err(format!("unknown option: {arg}")),
            _ => {
                if path.is_some() {
                    return Err("expected exactly one input file".to_string());
                }
                path = Some(arg.to_string());
            }
        }
        index += 1;
    }

    let path = path.ok_or_else(|| "missing input file".to_string())?;
    Ok(Command::Dump(Cli { path, width }))
}

fn parse_width(value: &str) -> Result<usize, String> {
    let width: usize = value
        .parse()
        .map_err(|_| format!("invalid width: {value}"))?;
    if !(1..=MAX_WIDTH).contains(&width) {
        return Err(format!("width must be between 1 and {MAX_WIDTH}"));
    }
    Ok(width)
}

fn run(path: String, width: usize) -> ExitCode {
    let file = match File::open(&path) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("hexd: cannot open {path}: {error}");
            return ExitCode::from(1);
        }
    };

    let stdout = io::stdout();
    let mut output = BufWriter::new(stdout.lock());
    match dump_reader(file, width, &mut output).and_then(|()| output.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("hexd: failed to write dump: {error}");
            ExitCode::from(1)
        }
    }
}

fn dump_reader<R: Read, W: Write>(mut reader: R, width: usize, out: &mut W) -> io::Result<()> {
    validate_width(width)?;
    let mut row = vec![0u8; width];
    let mut offset = 0u64;

    loop {
        let mut filled = 0;
        while filled < width {
            match reader.read(&mut row[filled..])? {
                0 => break,
                count => filled += count,
            }
        }

        if filled == 0 {
            break;
        }

        write_row(&row[..filled], offset, width, out)?;
        offset = offset.checked_add(filled as u64).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "byte offset overflow")
        })?;

        if filled < width {
            break;
        }
    }

    Ok(())
}

fn validate_width(width: usize) -> io::Result<()> {
    if (1..=MAX_WIDTH).contains(&width) {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("width must be between 1 and {MAX_WIDTH}"),
        ))
    }
}

fn write_row<W: Write>(row: &[u8], offset: u64, width: usize, out: &mut W) -> io::Result<()> {
    write!(out, "{offset:08x}  ")?;

    for column in 0..width {
        if column < row.len() {
            write!(out, "{:02x} ", row[column])?;
        } else {
            out.write_all(b"   ")?;
        }
        if width > 8 && column == 7 {
            out.write_all(b" ")?;
        }
    }

    out.write_all(b" |")?;

    for &byte in row {
        let display = if byte.is_ascii_graphic() || byte == b' ' {
            byte as char
        } else {
            '.'
        };
        write!(out, "{display}")?;
    }

    for _ in row.len()..width {
        out.write_all(b" ")?;
    }

    out.write_all(b"|\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    struct OneByte<R>(R);

    impl<R: Read> Read for OneByte<R> {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            if buffer.is_empty() {
                return Ok(0);
            }
            self.0.read(&mut buffer[..1])
        }
    }

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn renders_complete_row() {
        let input = [
            b'H', b'e', b'l', b'l', b'o', b',', b' ', b'w', b'o', b'r', b'l', b'd', b'!', 10,
            0, 0,
        ];
        let mut output = Vec::new();
        dump_reader(Cursor::new(input), 16, &mut output).unwrap();
        let text = String::from_utf8(output).unwrap();
        assert_eq!(
            text.trim_end(),
            "00000000  48 65 6c 6c 6f 2c 20 77  6f 72 6c 64 21 0a 00 00  |Hello, world!...|"
        );
    }

    #[test]
    fn pads_partial_row() {
        let mut output = Vec::new();
        dump_reader(Cursor::new([b'a', 10, 9]), 4, &mut output).unwrap();
        let text = String::from_utf8(output).unwrap();
        assert!(text.starts_with("00000000  61 0a 09 "));
        assert!(text.contains("|a.. |"));
    }

    #[test]
    fn advances_offsets() {
        let mut output = Vec::new();
        dump_reader(Cursor::new(b"abcdefghij"), 8, &mut output).unwrap();
        let text = String::from_utf8(output).unwrap();
        assert!(text.starts_with("00000000  61 62 63 64 65 66 67 68  |abcdefgh|"));
        assert!(text.contains("00000008  69 6a "));
    }

    #[test]
    fn handles_short_reads() {
        let mut expected = Vec::new();
        dump_reader(Cursor::new(b"abcdef"), 4, &mut expected).unwrap();

        let mut actual = Vec::new();
        dump_reader(OneByte(Cursor::new(b"abcdef")), 4, &mut actual).unwrap();

        assert_eq!(actual, expected);
    }

    #[test]
    fn parses_width_after_file() {
        let parsed = parse_args(&args(&["file.bin", "--width", "8"])).unwrap();
        assert_eq!(
            parsed,
            Command::Dump(Cli {
                path: "file.bin".to_string(),
                width: 8,
            })
        );
    }

    #[test]
    fn parses_width_before_file() {
        let parsed = parse_args(&args(&["--width=32", "file.bin"])).unwrap();
        assert_eq!(
            parsed,
            Command::Dump(Cli {
                path: "file.bin".to_string(),
                width: 32,
            })
        );
    }

    #[test]
    fn accepts_help_flag() {
        assert_eq!(parse_args(&args(&["--help"])).unwrap(), Command::Help);
        assert_eq!(parse_args(&args(&["-h"])).unwrap(), Command::Help);
    }

    #[test]
    fn rejects_bad_widths() {
        assert!(parse_args(&args(&["file.bin", "--width", "0"])).is_err());
        assert!(parse_args(&args(&["file.bin", "--width", "65"])).is_err());
        assert!(parse_args(&args(&["file.bin", "--width", "wide"])).is_err());
        assert!(parse_args(&args(&["file.bin", "--width"])).is_err());
    }

    #[test]
    fn rejects_missing_and_extra_files() {
        assert!(parse_args(&args(&[])).is_err());
        assert!(parse_args(&args(&["one.bin", "two.bin"])).is_err());
        assert!(parse_args(&args(&["file.bin", "--verbose"])).is_err());
    }

    #[test]
    fn rejects_zero_width_in_reader() {
        let mut output = Vec::new();
        let error = dump_reader(Cursor::new(b"abc"), 0, &mut output).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }
}
