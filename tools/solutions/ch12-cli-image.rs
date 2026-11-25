use std::error::Error;
use std::fs;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operation {
    Invert,
    Threshold(u8),
    Equalize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub input: String,
    pub output: String,
    pub op: Operation,
    pub verbose: bool,
}

pub fn parse_operation(s: &str) -> Result<Operation, &'static str> {
    if let Some(n) = s.strip_prefix("threshold=") {
        return match n.parse::<u8>() {
            Ok(t) => Ok(Operation::Threshold(t)),
            Err(_) => Err("threshold must be a number 0-255"),
        };
    }
    match s {
        "invert" => Ok(Operation::Invert),
        "equalize" => Ok(Operation::Equalize),
        _ => Err("unknown operation (use invert, equalize or threshold=N)"),
    }
}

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

#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

/// Already done: return the next PGM header token starting at `*pos`,
/// skipping whitespace and `#` comments. Afterwards `*pos` is the index
/// right after the token. None if the input ends first.
pub fn next_token<'a>(bytes: &'a [u8], pos: &mut usize) -> Option<&'a str> {
    loop {
        while *pos < bytes.len() && bytes[*pos].is_ascii_whitespace() {
            *pos += 1;
        }
        if *pos < bytes.len() && bytes[*pos] == b'#' {
            while *pos < bytes.len() && bytes[*pos] != b'\n' {
                *pos += 1;
            }
        } else {
            break;
        }
    }
    let start = *pos;
    while *pos < bytes.len() && !bytes[*pos].is_ascii_whitespace() {
        *pos += 1;
    }
    if start == *pos {
        return None;
    }
    std::str::from_utf8(&bytes[start..*pos]).ok()
}

fn number(tok: Option<&str>, what: &str) -> Result<usize, String> {
    let tok = tok.ok_or(format!("missing {what}"))?;
    tok.parse().map_err(|_| format!("{what} is not a number: {tok:?}"))
}

pub fn parse_pgm(bytes: &[u8]) -> Result<Image, String> {
    let mut pos = 0;
    let magic = next_token(bytes, &mut pos).ok_or("missing magic number")?;
    if magic != "P5" {
        return Err(format!("not a binary PGM: magic is {magic:?}, expected \"P5\""));
    }
    let width = number(next_token(bytes, &mut pos), "width")?;
    let height = number(next_token(bytes, &mut pos), "height")?;
    let maxval = number(next_token(bytes, &mut pos), "maxval")?;
    if width == 0 || height == 0 {
        return Err(format!("empty image: {width}x{height}"));
    }
    if maxval != 255 {
        return Err(format!("only 8-bit PGM (maxval 255) is supported, got {maxval}"));
    }
    pos += 1;
    let n = width * height;
    if bytes.len() < pos + n {
        return Err(format!("truncated pixel data: need {n} bytes, have {}", bytes.len().saturating_sub(pos)));
    }
    Ok(Image { width, height, pixels: bytes[pos..pos + n].to_vec() })
}

pub fn to_pgm(img: &Image) -> Vec<u8> {
    let mut out = format!("P5
{} {}
255
", img.width, img.height).into_bytes();
    out.extend_from_slice(&img.pixels);
    out
}

impl Image {
    pub fn invert(&mut self) {
        for p in &mut self.pixels {
            *p = 255 - *p;
        }
    }

    pub fn threshold(&mut self, t: u8) {
        for p in &mut self.pixels {
            *p = if *p >= t { 255 } else { 0 };
        }
    }

    pub fn equalize(&mut self) {
        let mut hist = [0usize; 256];
        for &p in &self.pixels {
            hist[p as usize] += 1;
        }
        let mut cdf = [0usize; 256];
        let mut sum = 0;
        for v in 0..256 {
            sum += hist[v];
            cdf[v] = sum;
        }
        let n = self.pixels.len();
        let mut cdf_min = 0;
        for &c in &cdf {
            if c > 0 {
                cdf_min = c;
                break;
            }
        }
        let den = n - cdf_min;
        if den == 0 {
            return;
        }
        let mut lut = [0u8; 256];
        for v in 0..256 {
            if cdf[v] >= cdf_min {
                lut[v] = (((cdf[v] - cdf_min) * 255 + den / 2) / den) as u8;
            }
        }
        for p in &mut self.pixels {
            *p = lut[*p as usize];
        }
    }

    pub fn apply(&mut self, op: Operation) {
        match op {
            Operation::Invert => self.invert(),
            Operation::Threshold(t) => self.threshold(t),
            Operation::Equalize => self.equalize(),
        }
    }
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let bytes = fs::read(&config.input)?;
    let mut img = parse_pgm(&bytes)?;
    img.apply(config.op);
    fs::write(&config.output, to_pgm(&img))?;
    if config.verbose {
        eprintln!(
            "imgtool: {}x{}, {:?}, {} pixels -> {}",
            img.width,
            img.height,
            config.op,
            img.pixels.len(),
            config.output
        );
    }
    Ok(())
}
