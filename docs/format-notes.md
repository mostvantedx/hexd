# Format notes

The renderer treats each input row as a fixed-width record. Offsets are byte counts from the beginning of the stream and are printed with `{:08x}` semantics: at least eight lowercase hexadecimal digits, with more digits if the offset requires them.

## Column layout

- Offset: eight or more hexadecimal digits.
- Separator: two spaces after the offset.
- Byte columns: two lowercase hexadecimal digits plus a trailing space.
- Group break: one extra space after the eighth byte when the width is greater than eight.
- Gutter: a space, a vertical bar, the printable representation, and a closing vertical bar.

## Partial rows

The final row may be shorter than the requested width. Missing byte columns are rendered as three spaces. Missing gutter positions are rendered as single spaces. This keeps every row the same visual width.

## Printable set

Bytes in the range `0x20` through `0x7e` are shown as ASCII characters. The space byte is shown as a space. All other bytes, including tab and newline, are shown as a dot.

## Width bounds

Widths below 1 or above 64 are rejected before any output is written. The command-line parser reports the same bounds as the rendering layer.
