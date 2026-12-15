# Width bounds

`--width` accepts an integer from 1 through 64. The default is 16. The bound is checked twice: once while parsing arguments and again before the reader starts, which protects callers that use the renderer directly.

## Examples

```sh
hexd archive.bin --width 8
hexd archive.bin --width=32
```

A width of 8 removes the extra group-break space because the row has no second group. A width of 16 inserts one space after the eighth byte.

## Failure behavior

A non-numeric value, zero, or a value above 64 produces an argument error and exit status 2. The renderer returns `InvalidInput` when called with an out-of-range width.
