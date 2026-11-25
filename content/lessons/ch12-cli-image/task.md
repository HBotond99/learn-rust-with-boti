# Task: imgtool

Your file is the crate's `lib.rs`. The helper `next_token` (reads one header token, skipping whitespace and `#` comments) is already written.

## 1 · `parse_operation(s: &str) -> Result<Operation, &'static str>`
- `"invert"` → `Operation::Invert`, `"equalize"` → `Operation::Equalize`
- `"threshold=N"` → `Operation::Threshold(N)` for `N` in `0..=255`. A missing or invalid number (`threshold=300`, `threshold=abc`) → `Err`.
- anything else → `Err`.

## 2 · `Config::build(args: &[String]) -> Result<Config, &'static str>`
`args[0]` is the program name, then input path, output path, operation. Fewer than 4 elements → `Err` with a message containing `usage`. Extra arguments are ignored. Errors from `parse_operation` are passed on. `verbose` is `true` if the environment variable `IMGTOOL_VERBOSE` is set (to any value).

## 3 · `parse_pgm(bytes: &[u8]) -> Result<Image, String>`
Read four header tokens with `next_token`: magic, width, height, maxval. Then skip **exactly one** byte (the whitespace after maxval); the next `width × height` bytes are the pixels. Return `Err` (any message) if:
- the magic isn't `P5`, a token is missing, or width/height/maxval isn't a number
- width or height is `0`
- maxval isn't `255`
- there are fewer than `width × height` data bytes (extra bytes are ignored)

## 4 · `to_pgm(img: &Image) -> Vec<u8>`
Exactly `P5\n{width} {height}\n255\n` followed by the pixels.

## 5 · image operations (`impl Image`)
- `invert`: `v → 255 − v`
- `threshold(t)`: `v >= t` → 255, else 0
- `equalize`: histogram equalization (see the slide). Use `new = ((cdf[v] − cdf_min) × 255 + den/2) / den` with `den = N − cdf_min` in integer arithmetic. If `den == 0` (all pixels equal), leave the image unchanged.
- `apply(op)`: call the matching operation.

## 6 · `run(config: Config) -> Result<(), Box<dyn Error>>`
Read `config.input` with `fs::read`, parse, apply `config.op`, write `to_pgm` to `config.output`. If `config.verbose`, print one line about the image to **stderr** with `eprintln!`. Every error is returned with `?`, never `unwrap`ped.

```hint
For 1, `strip_prefix` splits off the fixed part, and `parse::<u8>()` rejects 300 for you:

    if let Some(n) = s.strip_prefix("threshold=") {
        return match n.parse::<u8>() {
            Ok(t) => Ok(Operation::Threshold(t)),
            Err(_) => Err("threshold must be a number 0-255"),
        };
    }
```

```hint
For 3, turn a missing token into an error with `ok_or` and a bad number with `map_err`, then `?`:

    let mut pos = 0;
    let magic = next_token(bytes, &mut pos).ok_or("missing magic number")?;
    let width: usize = next_token(bytes, &mut pos)
        .ok_or("missing width")?
        .parse()
        .map_err(|_| "width is not a number")?;

`?` converts the `&str` into the function's `String` error automatically.
```

```hint
For 5, the histogram is `[usize; 256]` indexed by `v as usize`. Build `cdf` with a running sum, find `cdf_min` as the first non-zero entry, then compute a 256-entry lookup table and map every pixel through it.
```

```hint
For 6, `fs::read` returns `io::Error` and `parse_pgm` returns `String`. `?` converts both into `Box<dyn Error>`, so the whole body is four lines plus the `if config.verbose { eprintln!(…) }`.
```
