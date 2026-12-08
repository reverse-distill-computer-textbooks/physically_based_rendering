fn density(x: f64, technique: usize) -> f64 {
    if technique == 0 { 2.0*x } else { 2.0*(1.0-x) }
}

fn sample(u: f64, technique: usize) -> f64 {
    assert!(u > 0.0 && u < 1.0);
    if technique == 0 { u.sqrt() } else { u / (1.0 + (1.0-u).sqrt()) }
}

fn contribution(x: f64, share: f64) -> f64 {
    assert!(share > 0.0 && share < 1.0);
    let mix = share*density(x,0) + (1.0-share)*density(x,1);
    (x*x + (1.0-x).powi(4)) / mix
}

fn main() {
    let n = 16384;
    for share in [0.125, 0.5, 0.875] {
        let mut estimate = 0.0;
        for (tech, alpha) in [share, 1.0-share].into_iter().enumerate() {
            for i in 0..n {
                let u = (f64::from(i) + 0.5) / f64::from(n);
                let x = sample(u, tech);
                let cdf = if tech == 0 { x*x } else { x*(2.0-x) };
                assert!(x > 0.0 && x < 1.0 && (cdf-u).abs() < 1e-12);
                if share == 0.5 {
                    assert!((0.5*(density(x,0)+density(x,1))-1.0).abs() < 1e-12);
                }
                estimate += alpha*contribution(x,share)/f64::from(n);
            }
        }
        assert!((estimate-8.0/15.0).abs() < 8e-6, "{share}: {estimate}");
        assert!([0.0,1.0].into_iter().all(|x| contribution(x,share) > 0.0));
    }
    println!("98304 weighted samples; three mixture estimates and endpoint support passed");
}
