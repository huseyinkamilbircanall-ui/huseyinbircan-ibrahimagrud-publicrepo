mod power;
use std::{env, fs, process::ExitCode};

fn decode(input: &str) -> Result<Vec<u16>, String> {
    let mut lines = input.lines();
    let hex = match lines.next() {
        Some("tick,load_pct") => false,
        Some("tick,word_hex") => true,
        _ => return Err("unknown kit header".into()),
    };
    let mut data = Vec::new();
    for (i, line) in lines.enumerate() {
        let bad = || format!("invalid or missing sample at tick {i}");
        let (tick, value) = line.split_once(',').ok_or_else(bad)?;
        if tick.parse::<usize>().ok() != Some(i) {
            return Err(bad());
        }
        let n = if hex {
            if value.len() != 4 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(bad());
            }
            u16::from_str_radix(value, 16)
        } else {
            value.parse::<u16>()
        }
        .map_err(|_| bad())?;
        if n > 100 {
            return Err(bad());
        }
        data.push(n);
    }
    if data.is_empty() {
        return Err("empty capture".into());
    }
    Ok(data)
}

// Predict the next observation by learning the transition mean for each load bin.
#[derive(Default)]
struct Predictor {
    bins: [(u64, u64); 11],
    previous: Option<usize>,
}
impl Predictor {
    fn observe(&mut self, x: u16) -> f64 {
        if let Some(i) = self.previous {
            self.bins[i].0 += u64::from(x);
            self.bins[i].1 += 1;
        }
        let i = usize::from(x / 10);
        self.previous = Some(i);
        let (sum, n) = self.bins[i];
        if n == 0 {
            x as f64
        } else {
            sum as f64 / n as f64
        }
    }
}
#[derive(Default)]
struct Filter {
    mean: Option<f64>,
    streak: i8,
    hold: u8,
}
impl Filter {
    fn step(&mut self, x: u16) -> i8 {
        let x = f64::from(x);
        let m = self.mean.map_or(x, |old| 0.75 * old + 0.25 * x);
        self.mean = Some(m);
        if self.hold > 0 {
            self.hold -= 1;
            return 0;
        }
        let d = if m > 75.0 {
            1
        } else if m < 45.0 {
            -1
        } else {
            0
        };
        self.streak = if d != 0 && self.streak.signum() == d {
            self.streak + d
        } else {
            d
        };
        if self.streak.abs() == 3 {
            self.streak = 0;
            self.hold = 5;
            d
        } else {
            0
        }
    }
}
fn run() -> Result<(), String> {
    if env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--power")) {
        return power::simulate().map_err(|e| e.to_string());
    }
    let path = env::args_os()
        .nth(1)
        .ok_or("usage: retrofit <capture.csv>")?;
    let data = decode(&fs::read_to_string(path).map_err(|e| e.to_string())?)?;
    let mut model = Predictor::default();
    let mut filter = Filter::default();
    let (mut raw, mut filtered) = (0, 0);
    println!("tick,load_pct,next_estimate,ema,baseline_delta,review_delta");
    for (i, x) in data.into_iter().enumerate() {
        let a = (x as i16 - 60).signum();
        let b = filter.step(x);
        raw += usize::from(a != 0);
        filtered += usize::from(b != 0);
        println!(
            "{i},{x},{:.2},{:.2},{a},{b}",
            model.observe(x),
            filter.mean.unwrap()
        );
    }
    eprintln!("nonzero recommendations: baseline={raw} filtered={filtered}");
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn equivalent_kits() {
        assert_eq!(
            decode(include_str!("../kits/load.csv")).unwrap(),
            decode(include_str!("../kits/words.csv")).unwrap()
        )
    }
    #[test]
    fn rejects_bad_data() {
        for s in [
            "tick,load_pct\n0,101",
            "tick,word_hex\n0,0F",
            "tick,load_pct\n1,50",
            "tick,load_pct\n0,50\n0,51",
            "tick,load_pct",
            "other",
        ] {
            assert!(decode(s).is_err())
        }
    }
    #[test]
    fn jitter() {
        let mut f = Filter::default();
        for x in [59, 61].into_iter().cycle().take(100) {
            assert_eq!(f.step(x), 0)
        }
    }
    #[test]
    fn sustained() {
        for (x, d) in [(90, 1), (20, -1)] {
            let mut f = Filter::default();
            assert_eq!(
                (0..11).map(|_| f.step(x)).collect::<Vec<_>>(),
                [0, 0, d, 0, 0, 0, 0, 0, 0, 0, d]
            )
        }
    }
    #[test]
    fn learns() {
        let mut p = Predictor::default();
        p.observe(55);
        p.observe(80);
        assert_eq!(p.observe(55), 80.0)
    }
}
