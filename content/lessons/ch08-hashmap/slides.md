# HashMap<K, V>: look up by key

```rust
use std::collections::HashMap;

let mut alarms: HashMap<String, u32> = HashMap::new();
alarms.insert(String::from("SpO2 low"), 3);
alarms.insert(String::from("lead off"), 1);

let n: Option<&u32> = alarms.get("SpO2 low");   // Some(&3)
let gone: Option<u32> = alarms.remove("lead off"); // Some(1)
let has = alarms.contains_key("asystole");       // false
```

- Keys must implement `Eq + Hash` (integers, `char`, `String`, `&str`, tuples of those). **Not `f32`**, because `NaN != NaN`.
- `HashMap` isn't in the prelude: you need the `use`.
- `insert` on an existing key **replaces** the value and returns the old one as `Option<V>`.
- Ownership: `insert(k, v)` moves `k` and `v` into the map.

```book
[8.3 Storing Keys with Associated Values in Hash Maps](https://doc.rust-lang.org/book/ch08-03-hash-maps.html)
```

---

# The entry API: count without a double lookup

The classic "count occurrences" problem:

```rust
let mut hist: HashMap<u8, u32> = HashMap::new();
for &p in pixels {
    *hist.entry(p).or_insert(0) += 1;
}
```

- `entry(key)` finds the slot for `key` once.
- `.or_insert(0)` puts `0` there if it was empty, and returns `&mut u32` either way.
- `*… += 1` increments through that mutable reference.

Variants: `.or_default()` (uses `Default`, `0` for numbers), `.or_insert_with(|| expensive())`, `.and_modify(|c| *c += 1).or_insert(1)`.

```why
The naive version, `if let Some(c) = map.get_mut(&k) { … } else { map.insert(k, 1) }`, hashes the key twice and is longer. `entry` expresses "get or create" as one operation. It's the most-used HashMap idiom by far.
```

---

# Iteration order is not guaranteed

```rust
for (intensity, count) in &hist {
    println!("{intensity}: {count}");   // order may differ every run!
}
```

`HashMap` uses a randomly seeded hash (SipHash) to defend against denial-of-service inputs. The order you see can change **between runs** of the same program.

Consequences:
- Never let output or a decision depend on HashMap order. "First max found" is **non-deterministic** when two keys tie.
- Break ties explicitly (e.g. smallest key wins), or collect and sort: `let mut v: Vec<_> = hist.iter().collect(); v.sort();`
- Need sorted keys? Use `BTreeMap`: same API, ordered by key.

```eng
A test that passes 9 runs out of 10 because of HashMap order is a classic flaky test. In a medical device, an alarm priority that depends on hash order would be a non-reproducible bug report.
```

---

# The image histogram

A grayscale image is a list of intensities `0..=255`. Its **histogram** counts how many pixels have each intensity.

```visual
{ "type": "plot", "title": "Histogram of a low-contrast X-ray-like image", "xLabel": "intensity", "yLabel": "pixels",
  "series": [{ "name": "count", "data": [0,0,0,0,0,0,0,0,0,0,0,0,2,5,11,22,38,57,74,85,88,80,66,49,33,20,12,7,4,2,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0], "step": true }] }
```

(Here 64 bins of 4 intensities each.) Everything sits in a narrow band in the middle: the image looks grey and flat. Medical images (X-ray, ultrasound, low-light microscopy) often look like this straight from the sensor.

---

# Histogram equalization

Idea: spread the intensities so that each output level is used about equally often. The mapping is the **cumulative distribution function** (CDF), rescaled to `0..=255`:

```text
cdf(v)  = number of pixels with intensity ≤ v
lut[v]  = round( (cdf(v) − cdf_min) × 255 / (total − cdf_min) )
```

- `cdf_min` = the CDF at the darkest intensity that actually appears, so it maps to `0`.
- The brightest intensity maps to `255`.
- The result is a **lookup table** `[u8; 256]`: then each pixel becomes `lut[p as usize]`.

```eng
The CDF of a random variable, used as a transfer function, turns any distribution into a uniform one: that's the probability integral transform. Histogram equalization is that theorem applied to pixels. CLAHE, its local version, is standard in radiology viewers.
```

---

# On an MCU: just use an array

For keys `0..=255`, a HashMap is overkill:

```rust
let mut hist = [0u32; 256];        // 1 KB, on the stack or in a static
for &p in pixels {
    hist[p as usize] += 1;          // p: u8 can never be out of bounds
}
```

| | `HashMap<u8, u32>` | `[u32; 256]` |
|---|---|---|
| memory | heap, grows, overhead per entry | exactly 1024 bytes, fixed |
| lookup | hash + probe | one indexed load |
| order | random | by intensity, for free |
| needs `std` / allocator | yes | no |

**Use a HashMap when keys are sparse or unbounded** (sensor IDs, alarm names, MAC addresses), and a plain array when keys are small dense integers. On `no_std`, `heapless::FnvIndexMap<K, V, N>` is the fixed-capacity map.

---

# Recap

- `HashMap<K, V>`: `insert`, `get` (→ `Option<&V>`), `remove`, `contains_key`. Keys need `Eq + Hash`.
- Counting: `*map.entry(k).or_insert(0) += 1;`
- Iteration order is unspecified and can change between runs. Break ties explicitly or use `BTreeMap`.
- Histogram → CDF → lookup table = histogram equalization.
- Dense small keys (like `u8` intensities) → a `[u32; 256]` array is faster and heap-free.

**Task:** build an intensity histogram with the entry API, find the most frequent intensity (deterministically), make the MCU-style array histogram, then compute and apply an equalization lookup table to a low-contrast image.
