use std::io::{self, Write};

// Each job is a whole synchronization group. Its internal schedule never changes.
const JOBS: usize = 8;
const PERIOD: usize = 20;
const STEPS: usize = 50;
const ACTIVE: usize = 12;
const DT_MS: usize = 10;

fn power(t: usize, start: usize) -> usize {
    match t.checked_sub(start) {
        Some(age) if age < PERIOD * STEPS => {
            if age % PERIOD < ACTIVE {
                100
            } else {
                40
            }
        }
        _ => 0,
    }
}

fn total(t: usize, span: usize) -> usize {
    (0..JOBS).map(|job| power(t, 1 + job * span / JOBS)).sum()
}

pub fn simulate() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "ms,sync_kw,stagger_kw")?;
    for t in 0..=PERIOD * (STEPS + 1) + 1 {
        writeln!(out, "{},{},{}", t * DT_MS, total(t, 0), total(t, PERIOD))?;
    }
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn energy_and_boundaries() {
        for span in 0..=PERIOD {
            assert_eq!(total(0, span), 0);
            assert_eq!(total(1021, span), 0);
            let sum: usize = (0..=1021).map(|t| total(t, span)).sum();
            assert_eq!(sum, 608000);
        }
    }

    #[test]
    fn reduces_interior_swing() {
        let series: Vec<_> = (21..=1000).map(|t| total(t, PERIOD)).collect();
        assert_eq!(
            series.iter().max().unwrap() - series.iter().min().unwrap(),
            60
        );
    }
}
