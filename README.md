# hexd

`hexd` is a small Rust utility for reading log archives and other binary files as fixed-width hexadecimal rows. Each row contains an eight-digit offset, hexadecimal byte columns, and an ASCII gutter that marks non-printable bytes with a dot.

Source: https://github.com/mostvantedx/hexd

## Quick start

```sh
cargo run -- archive.bin --width 16
```

For a 16-byte input containing `Hello, world!` followed by a newline and two zero bytes, the output is:

```text
00000000  48 65 6c 6c 6f 2c 20 77  6f 72 6c 64 21 0a 00 00  |Hello, world!...|
```

The default width is 16 bytes. Widths from 1 through 64 are accepted. The command reads the named file and writes the dump to standard output; it does not modify the input.

## How it works

The reader fills a row buffer before rendering it. Partial rows at end of file are padded so the ASCII gutter stays aligned. Offsets count bytes from the start of the input and are printed in lowercase hexadecimal with a minimum width of eight digits.

Printable ASCII bytes, including the space character, appear unchanged in the gutter. Every other byte appears as `.`. This keeps the gutter readable without hiding the byte values.

When the width is greater than eight, one extra space separates the first eight bytes from the remaining columns. Widths of eight or less do not include that group break.

## Options

| Option | Meaning |
| --- | --- |
| `--width N` | Number of bytes per row, from 1 to 64. Default: 16. |
| `--width=N` | Same as `--width N`. |
| `-h`, `--help` | Print usage and exit with status 0. |

Exit status is 0 on success, 1 for input or output errors, and 2 for invalid arguments. A missing file name, a second file name, an unknown option, or an out-of-range width all produce status 2.

## Output format

The offset field is followed by two spaces. Each byte is two lowercase hexadecimal digits and a trailing space. When the width is greater than eight, an extra space separates the first eight bytes from the rest. The gutter is enclosed in vertical bars.

Rows are emitted in order. The final row may contain fewer than `--width` bytes; the missing byte columns and gutter positions are filled with spaces. The output always ends with a newline after the final row.

For log archives, this layout makes it possible to compare offsets with surrounding notes while still seeing printable fragments. The viewer does not attempt to decode compressed or structured formats.

With `--width 8`, the same input begins:

```text
00000000  48 65 6c 6c 6f 2c 20 77  |Hello, w|
00000008  6f 72 6c 64 21 0a 00 00  |orld!...|
```

## Development and tests

```sh
cargo test
cargo check --all-targets
```

The test suite covers complete rows, partial rows, non-printable bytes, argument parsing, width bounds, and readers that return short reads. The project uses only the Rust standard library and has no build script.

## Limitations and license

The tool is intended for inspection, not for reconstructing files. It reads input sequentially and does not seek, so it works with pipes and regular files. Output is written to standard output.

Licensed under the MIT license. See `LICENSE`.
