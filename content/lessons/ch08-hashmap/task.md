# Task: histogram equalization

Pixels are grayscale `u8` values (0 = black, 255 = white), row-major.

## 1 · `histogram(pixels: &[u8]) -> HashMap<u8, u32>`
Count each intensity with the **entry API**. Only intensities that occur get an entry: no zero counts. Empty input → empty map.

## 2 · `most_frequent(hist: &HashMap<u8, u32>) -> Option<u8>`
The intensity with the highest count. If several tie, return the **smallest** intensity, so the answer doesn't depend on iteration order. Empty map → `None`.

## 3 · `dense_histogram(pixels: &[u8]) -> [u32; 256]`
The same counts as an array indexed by intensity: the MCU-friendly version.

## 4 · `equalization_lut(hist: &HashMap<u8, u32>) -> [u8; 256]`
Let `total` = sum of all counts, `cdf(v)` = sum of counts for intensities `≤ v`, and `cdf_min` = the count of the smallest intensity present. Then for every `v` in `0..=255`:

```text
lut[v] = ((cdf(v) − cdf_min) × 255 + (total − cdf_min) / 2) / (total − cdf_min)
```

using integer arithmetic in `u64` (the `+ (total − cdf_min) / 2` rounds to nearest). Intensities below the darkest present one have `cdf(v) < cdf_min`: map them to `0` (use `saturating_sub`).

If `total == cdf_min` (empty map, or only one distinct intensity), return the **identity** table `lut[v] = v`. There's nothing to stretch, and this avoids dividing by zero.

Example: pixels `[10, 10, 20, 30]` → `lut[10] = 0`, `lut[20] = 128`, `lut[30] = 255`.

## 5 · `apply_lut(pixels: &[u8], lut: &[u8; 256]) -> Vec<u8>`
A new image with every pixel `p` replaced by `lut[p as usize]`.

```hint
For 1:

    let mut hist = HashMap::new();
    for &p in pixels {
        *hist.entry(p).or_insert(0) += 1;
    }
    hist
```

```hint
For 2, keep a `best: Option<(u8, u32)>` while iterating. Replace it when the count is higher, **or** when the count is equal and the intensity is smaller.
```

```hint
For 4, the HashMap has no order, so walk the intensities yourself: `for v in 0..=255u8 { let c = hist.get(&v).copied().unwrap_or(0); … }`, keeping a running `cdf`. `cdf_min` is the `cdf` at the first `v` with `c > 0`.
```

```hint
For 5, `let mut out = Vec::with_capacity(pixels.len());`, then push `lut[p as usize]` for every pixel.
```
