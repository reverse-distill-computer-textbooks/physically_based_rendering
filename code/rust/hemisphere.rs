use std::f64::consts::PI;

fn direction(u: f64, v: f64, cosine_weighted: bool) -> ([f64; 3], f64) {
    assert!(u > 0.0 && u < 1.0 && (0.0..1.0).contains(&v));
    let z = if cosine_weighted { u.sqrt() } else { u };
    let r = (1.0 - z * z).sqrt();
    let (sin, cos) = (2.0 * PI * v).sin_cos();
    let pdf = if cosine_weighted { z / PI } else { 1.0 / (2.0 * PI) };
    ([r * cos, r * sin, z], pdf)
}

fn main() {
    let n = 4096;
    let mut totals = [[0.0; 4]; 2];
    let mut moment = 0.0;
    for i in 0..n {
        let u = (f64::from(i) + 0.5) / f64::from(n);
        let v = f64::from(i * 1597 % n) / f64::from(n);
        for (mode, row) in totals.iter_mut().enumerate() {
            let ([x, y, z], pdf) = direction(u, v, mode == 1);
            assert!(z > 0.0 && pdf > 0.0 && (x*x + y*y + z*z - 1.0).abs() < 1e-12);
            assert!(((if mode == 1 { z*z } else { z }) - u).abs() < 1e-12);
            if mode == 1 { moment += z / f64::from(n); }
            for (k, total) in row.iter_mut().enumerate() {
                let contribution = z.powi(k as i32 + 1) / pdf;
                *total += contribution / f64::from(n);
                if mode == 1 && k == 0 { assert!((contribution - PI).abs() < 1e-12); }
            }
        }
    }
    for row in totals {
        for (k, estimate) in row.into_iter().enumerate() {
            assert!((estimate - 2.0*PI/(k+2) as f64).abs() < 2e-4);
        }
    }
    assert!((moment - 2.0/3.0).abs() < 1e-5);
    println!("8192 directions; eight analytic integrals and cosine moment passed");
}
