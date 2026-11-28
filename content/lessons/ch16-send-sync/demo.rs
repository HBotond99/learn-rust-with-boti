// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the slider under the Run output to use more or fewer threads: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    use std::sync::{Arc, Mutex};
    let ok = |good: bool, expected: &str| if good { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 1 · statistics for one ADC channel, in millivolts
    let mut ch0 = Stats::new();
    for mv in [1200, 1250, 1180] {
        ch0.add(mv);
    }
    let want = Stats { count: 3, sum: 3630, min: 1180, max: 1250 };
    println!("1. add 1200, 1250, 1180 mV → {ch0:?}  {}", ok(ch0 == want, &format!("{want:?}")));
    println!("   mean() → {:?}  {}, mean of an empty Stats → {:?}  {}", ch0.mean(), ok(ch0.mean() == Some(1210.0), "Some(1210.0)"),
        Stats::new().mean(), ok(Stats::new().mean().is_none(), "None"));
    let mut all = Stats::new();
    all.merge(&ch0);
    let mut same = ch0;
    same.merge(&Stats::new());
    println!("   merge into an empty Stats → a copy of ch0  {}, merging an empty one changes nothing  {}", ok(all == ch0, "ch0's values"), ok(same == ch0, "ch0's values"));

    // 2 · three channels summed on three threads into ONE shared Stats behind Arc<Mutex<…>>
    let shared = Arc::new(Mutex::new(Stats::new()));
    let batches = vec![vec![1200, 1250, 1180], vec![900, 950], vec![2000, 2100, 1900, 2050]];
    for handle in spawn_accumulators(Arc::clone(&shared), batches) {
        handle.join().unwrap();
    }
    let total = *shared.lock().unwrap();
    let want = Stats { count: 9, sum: 13_530, min: 900, max: 2100 };
    println!("2. spawn_accumulators, 3 threads → {total:?}  {}", ok(total == want, &format!("{want:?}")));
    println!("   mean {:.1} mV; Arc owners left after join: {}  {}", total.mean().unwrap_or(0.0), Arc::strong_count(&shared),
        ok(Arc::strong_count(&shared) == 1, "1 (each thread dropped its clone)"));

    // 3 · a lock-free event counter hammered by several threads at once
    let threads = boti::slider("threads recording events", 4.0, 1.0, 16.0) as u32;
    let counter = Arc::new(EventCounter::new());
    let workers: Vec<_> = (0..threads).map(|_| {
        let c = Arc::clone(&counter);
        std::thread::spawn(move || (0..250).map(|_| c.record()).collect::<Vec<u32>>()) // keep every number record() returned
    }).collect();
    let mut numbers: Vec<u32> = workers.into_iter().flat_map(|w| w.join().unwrap()).collect();
    numbers.sort();
    let n = threads * 250;
    let unique = numbers == (1..=n).collect::<Vec<u32>>();
    println!("3. {threads} threads × 250 record() → get() = {}  {}", counter.get(), ok(counter.get() == n, &n.to_string()));
    println!("   every record() returned a different number 1…{n}  {}", ok(unique, "no duplicates (use one fetch_add)"));
    let taken = counter.take();
    println!("   take() → {taken}, then get() → {}  {}, the next record() → {}", counter.get(), ok(taken == n && counter.get() == 0, &format!("{n}, then 0")), counter.record());

    // 4 · hand a batch of readings to a worker thread; the Vec moves into the thread (Send + 'static)
    let worker = spawn_worker(vec![3300, 3290, 3310], |v: Vec<i32>| v.iter().sum::<i32>() / v.len() as i32);
    let avg = worker.join().unwrap();
    println!("4. spawn_worker averages [3300, 3290, 3310] → {avg} mV  {}", ok(avg == 3300, "3300"));
}
