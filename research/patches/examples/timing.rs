use curved_patches::{regress, rng::Rng};
fn main() {
    let mut r = Rng::new(1);
    let x: Vec<[f64; 5]> = (0..1000)
        .map(|_| {
            let (a, b) = (r.normal(), r.normal());
            [a, b, a * a, a * b, b * b]
        })
        .collect();
    let y: Vec<f64> = x
        .iter()
        .map(|x| 7.3 * x[0] - 2.21 * x[2] + 3.7 * r.normal())
        .collect();
    let w = vec![1.; 1000];
    for n in [256, 512, 1500, 4000] {
        let t = std::time::Instant::now();
        for _ in 0..50 {
            regress::fit(&x, &y, &w, [0., 0., 8., 8., 8.], n).unwrap();
        }
        println!(
            "{:.2} ms per Makoto fit of {n} rows",
            t.elapsed().as_secs_f64() * 20.
        );
    }
}
