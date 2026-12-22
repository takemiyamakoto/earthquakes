//! Ordered parallel map on scoped threads. Results never depend on timing.
//! A map called from inside another runs on the calling thread.

use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

thread_local!(static INSIDE: Cell<bool> = const { Cell::new(false) });

pub fn map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    if items.len() < 2 || INSIDE.get() {
        return items.iter().map(f).collect();
    }
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    // Leave half the machine free. ATLAS_THREADS overrides this.
    let threads = std::env::var("ATLAS_THREADS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(cores.div_ceil(2))
        .clamp(1, items.len().max(1));
    let next = AtomicUsize::new(0);
    let slots: Vec<Mutex<Option<R>>> = items.iter().map(|_| Mutex::new(None)).collect();
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                INSIDE.set(true);
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= items.len() {
                        break;
                    }
                    let value = f(&items[i]);
                    *slots[i].lock().unwrap() = Some(value);
                }
            });
        }
    });
    slots
        .into_iter()
        .map(|s| s.into_inner().unwrap().unwrap())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::map;

    #[test]
    fn nested_maps_keep_order() {
        let rows: Vec<usize> = (0..40).collect();
        let out = map(&rows, |&i| map(&rows, |&j| i * j));
        assert!(out
            .iter()
            .enumerate()
            .all(|(i, r)| r.iter().enumerate().all(|(j, v)| *v == i * j)));
        assert!(map(&Vec::<usize>::new(), |i| *i).is_empty());
    }
}
