mod pow_sha256;

use colored::*;
use pow_sha256::f3;
use std::fmt::Write;

fn hex32(b: &[u8; 32]) -> String {
    let mut s = String::with_capacity(64);
    for x in b {
        let _ = write!(&mut s, "{:02x}", x);
    }
    s
}

fn stats(mut v: Vec<u32>) -> (u32, u32, f64, f64) {
    v.sort_unstable();
    let min = *v.first().unwrap();
    let max = *v.last().unwrap();
    let mean = v.iter().map(|&x| x as f64).sum::<f64>() / (v.len() as f64);
    let med = if v.len() % 2 == 1 {
        v[v.len() / 2] as f64
    } else {
        (v[v.len() / 2 - 1] as f64 + v[v.len() / 2] as f64) / 2.0
    };
    (min, max, mean, med)
}

fn main() {
    let base_message = b"Same message for all N";
    let trials = 12usize;
    let ns = [4u32, 8u32, 12u32];

    for &n in &ns {
        let mut nonces = Vec::with_capacity(trials);
        let mut message = base_message.to_vec();
        println!("-------------------\nN = {}", n);

        for t in 1..=trials {
            let (nonce, hash) = f3(&message, n, 0);
            println!(
                "trial {:02}: nonce={} hash={}",
                t.to_string().yellow(),
                nonce.to_string().green(),
                hex32(&hash).cyan()
            );
            nonces.push(nonce);
            message.extend_from_slice(t.to_string().as_bytes());
        }

        let (min, max, mean, med) = stats(nonces);
        print!(
            "summary: min={} max={} mean={:.2} median={:.2}\n",
            min.to_string().green(),
            max.to_string().red(),
            mean.to_string().blue(),
            med.to_string().purple()
        );
    }
}
