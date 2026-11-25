# The project: `imgtool`

The book builds `minigrep`, a small `grep`. We build the same architecture for images:

```text
$ imgtool xray.pgm xray_eq.pgm equalize
$ imgtool cells.pgm mask.pgm threshold=128
$ IMGTOOL_VERBOSE=1 imgtool scan.pgm out.pgm invert
imgtool: 256×256, Invert, 65536 pixels → out.pgm
```

Everything from the last chapters comes together: `Result` and `?` (ch9), structs and enums (ch5–6), `Vec` and slices (ch4, ch8), tests (ch11), plus three new pieces of the standard library: `std::env`, `std::fs` and `eprintln!`.

```why
Command-line tools are where engineers use Rust first: converting logged sensor data, preprocessing images, flashing and configuring boards. One static binary, no runtime, no "works on my Python version".
```

```book
[12 An I/O Project](https://doc.rust-lang.org/book/ch12-00-an-io-project.html) · [12.1 Command Line Arguments](https://doc.rust-lang.org/book/ch12-01-accepting-command-line-arguments.html) · [12.2 Reading a File](https://doc.rust-lang.org/book/ch12-02-reading-a-file.html)
```

---

# The PGM image format

**Binary PGM** (`P5`) is the simplest grayscale format there is: an ASCII header, then raw bytes.

```text
P5                  ← magic number: binary grayscale
# made by GIMP      ← comment lines start with #
256 256             ← width height
255                 ← maximum value (we support 255 = 8 bit)
⟨one whitespace byte⟩⟨width × height bytes, row by row⟩
```

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,    // row-major: pixel (x, y) is pixels[y * width + x]
}
```

Header tokens are separated by any whitespace. After `maxval` comes **exactly one** whitespace byte; the pixel data may itself start with a byte that looks like a space (value 32), so don't skip more.

```eng
PGM is what you dump from a camera module or a microscope over UART when you want to look at raw frames: no compression, no library, trivially written by firmware with a `write!` of the header and one `write_all` of the frame buffer.
```

---

# Reading arguments: `Config::build`

```rust
let args: Vec<String> = std::env::args().collect();
// args[0] = program name, args[1..] = what the user typed
```

Parsing goes into a constructor that returns a `Result`, not into `main`:

```rust
impl Config {
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 4 {
            return Err("usage: imgtool <input.pgm> <output.pgm> <invert|equalize|threshold=N>");
        }
        let input = args[1].clone();
        let output = args[2].clone();
        let op = parse_operation(&args[3])?;
        let verbose = std::env::var("IMGTOOL_VERBOSE").is_ok();
        Ok(Config { input, output, op, verbose })
    }
}
```

- `build`, not `new`: by convention `new` doesn't fail.
- `&'static str` errors are fine here: every message is a literal (last chapter's `'static`).
- `.clone()` copies the strings so `Config` owns its data. That's a small cost for much simpler code (chapter 13 shows how to avoid it with an iterator).

```book
[12.3 Refactoring: Modularity and Error Handling](https://doc.rust-lang.org/book/ch12-03-improving-error-handling-and-modularity.html)
```

---

# `main.rs` thin, `lib.rs` testable

```rust
// src/main.rs: only glue and error reporting
use std::{env, process};
use imgtool::Config;

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });
    if let Err(e) = imgtool::run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}
```

```rust
// src/lib.rs: all the logic
pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let bytes = fs::read(&config.input)?;       // io::Error  → Box<dyn Error>
    let mut img = parse_pgm(&bytes)?;           // String     → Box<dyn Error>
    img.apply(config.op);
    fs::write(&config.output, to_pgm(&img))?;
    Ok(())
}
```

`Box<dyn Error>` means "any error type". `?` converts each concrete error into it, so one function can fail in several different ways. In this task your file **is** `lib.rs`; `main.rs` lives only on this slide.

---

# Histogram equalization

A low-contrast X-ray uses only grey levels 100–140 of 0–255. Equalization spreads them over the full range using the **cumulative histogram** (CDF):

```text
hist[v]  = number of pixels with value v
cdf[v]   = hist[0] + hist[1] + … + hist[v]
cdf_min  = the smallest non-zero cdf value
new(v)   = round( (cdf[v] − cdf_min) / (N − cdf_min) × 255 )      N = number of pixels
```

The darkest used level becomes 0, the brightest becomes 255, and levels in between are spaced by how many pixels use them. If all pixels have the same value (`N == cdf_min`), leave the image unchanged.

Integer version without floats (good habit for an FPU-less MCU):

```rust
let den = n - cdf_min;
let new = ((cdf[v] - cdf_min) * 255 + den / 2) / den;   // + den/2 = round to nearest
```

```eng
Histogram equalization is a standard first step for X-ray, ultrasound and microscopy images, and the basis of CLAHE, its adaptive, tile-based cousin. It's a monotonic mapping, so it never swaps the order of two grey levels.
```

---

# Testing the library: TDD

The book writes the test **first**, watches it fail, then implements. With a pure `Image` type this is easy, because no files are needed:

```rust
#[test]
fn equalize_spreads_levels() {
    let mut img = Image { width: 6, height: 1, pixels: vec![40, 80, 80, 120, 160, 200] };
    img.equalize();
    assert_eq!(img.pixels, [0, 102, 102, 153, 204, 255]);
}
```

For `run`, which touches the file system, a test writes a real file into the OS temp directory:

```rust
let dir = std::env::temp_dir().join("imgtool-test");
std::fs::create_dir_all(&dir)?;
std::fs::write(dir.join("in.pgm"), to_pgm(&phantom))?;
```

```book
[12.4 Developing the Library's Functionality with TDD](https://doc.rust-lang.org/book/ch12-04-testing-the-librarys-functionality.html)
```

---

# Environment variables and stderr

**Environment variables** configure behaviour without changing the command line:

```rust
let verbose = std::env::var("IMGTOOL_VERBOSE").is_ok();   // set to anything = on
```

```text
$ IMGTOOL_VERBOSE=1 imgtool in.pgm out.pgm equalize          # bash
PS> $env:IMGTOOL_VERBOSE=1; imgtool in.pgm out.pgm equalize   # PowerShell
```

**stdout vs. stderr:** `println!` writes to stdout, the program's *output*. `eprintln!` writes to stderr, for *diagnostics*. When a user redirects `imgtool … > result.txt`, errors and verbose logs still appear on the screen instead of disappearing into the file.

Since edition 2024, `std::env::set_var` is an `unsafe fn`: changing the environment while another thread reads it is undefined behaviour on some platforms. Read env vars freely; set them only in single-threaded setup code (or tests run with one thread).

```book
[12.5 Working with Environment Variables](https://doc.rust-lang.org/book/ch12-05-working-with-environment-variables.html) · [12.6 Writing Error Messages to Standard Error](https://doc.rust-lang.org/book/ch12-06-writing-to-stderr-instead-of-stdout.html)
```

---

# Recap

- `env::args().collect()` → `Config::build(&args) -> Result<Config, &'static str>`.
- `main.rs` only reports errors (`eprintln!` + `process::exit(1)`); all logic lives in `lib.rs`, where it can be tested.
- `run() -> Result<(), Box<dyn Error>>`: `?` turns any error type into the boxed one.
- `fs::read` / `fs::write` for files, `env::var` for settings, `eprintln!` for diagnostics.
- PGM P5 = ASCII header + raw bytes. Equalization = map each level through the normalized CDF.

**Task:** build `imgtool`'s library: argument parsing, a PGM reader and writer, invert / threshold / equalize, and `run()`. The tests run it on a synthetic low-contrast phantom and show the images before and after.
