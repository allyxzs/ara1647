//! Data-logger core: calibration, statistics, drift, range checks (no crates).
#[derive(Clone, Debug)]
pub struct Channel { pub name: String, pub unit: String, pub offset: f64, pub gain: f64,
    pub min: f64, pub max: f64, pub samples: Vec<f64> }
#[derive(Clone, Debug)]
pub struct ChannelReport { pub name: String, pub unit: String, pub offset: f64, pub gain: f64,
    pub count: usize, pub mean: f64, pub min_seen: f64, pub max_seen: f64, pub std_dev: f64,
    pub drift: f64, pub out_of_range: usize, pub status: String, pub corrected: Vec<f64> }
#[derive(Clone, Debug)]
pub struct Summary { pub channels: Vec<ChannelReport>, pub samples: usize,
    pub out_of_range: usize, pub alerts: usize }

pub fn demo_channels() -> Vec<Channel> {
    vec![
        Channel { name: "temperature".into(), unit: "C".into(), offset: 0.4, gain: 1.02,
            min: -10.0, max: 50.0, samples: vec![22.0,23.0,24.0,25.0,24.0,26.0,27.0] },
        Channel { name: "humidity".into(), unit: "%".into(), offset: 0.0, gain: 1.0,
            min: 0.0, max: 100.0, samples: vec![55.0,57.0,54.0,58.0,60.0,59.0,57.0] },
        Channel { name: "pressure".into(), unit: "hPa".into(), offset: 1.5, gain: 1.0,
            min: 950.0, max: 1050.0, samples: vec![1012.0,1011.0,1010.0,1010.0,1009.0,1008.0,1008.0] },
        Channel { name: "light".into(), unit: "lux".into(), offset: 0.0, gain: 1.05,
            min: 0.0, max: 100000.0, samples: vec![300.0,420.0,650.0,800.0,720.0,500.0,350.0] },
    ]
}

pub fn analyze(channels: &[Channel]) -> Result<Summary, String> {
    if channels.is_empty() { return Err("at least one channel is required".into()); }
    let mut reports = Vec::new();
    for c in channels {
        if c.name.trim().is_empty() { return Err("channel name must not be empty".into()); }
        if c.samples.is_empty() { return Err(format!("channel {} has no samples", c.name)); }
        if !c.gain.is_finite() || !c.offset.is_finite() || c.gain == 0.0 {
            return Err(format!("channel {} needs finite non-zero gain and finite offset", c.name));
        }
        if c.min > c.max { return Err(format!("channel {} min must be <= max", c.name)); }
        if c.samples.iter().any(|v| !v.is_finite()) {
            return Err(format!("channel {} samples must be finite", c.name));
        }
        let corrected: Vec<f64> = c.samples.iter().map(|v| v * c.gain + c.offset).collect();
        let count = corrected.len();
        let mean = corrected.iter().sum::<f64>() / count as f64;
        let var = corrected.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / count as f64;
        let out = corrected.iter().filter(|v| **v < c.min || **v > c.max).count();
        reports.push(ChannelReport {
            name: c.name.clone(), unit: c.unit.clone(), offset: c.offset, gain: c.gain,
            count, mean,
            min_seen: corrected.iter().cloned().fold(f64::INFINITY, f64::min),
            max_seen: corrected.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
            std_dev: var.sqrt(),
            drift: corrected[count - 1] - corrected[0],
            out_of_range: out,
            status: if out > 0 { "alert".into() } else { "ok".into() },
            corrected,
        });
    }
    Ok(Summary {
        samples: reports.iter().map(|r| r.count).sum(),
        out_of_range: reports.iter().map(|r| r.out_of_range).sum(),
        alerts: reports.iter().filter(|r| r.status == "alert").count(),
        channels: reports,
    })
}

fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
pub fn summary_json(s: &Summary) -> String {
    let chans: Vec<String> = s.channels.iter().map(|c| {
        let vals: Vec<String> = c.corrected.iter().map(|v| format!("{:.4}", v)).collect();
        format!("{{\"name\":\"{}\",\"unit\":\"{}\",\"offset\":{},\"gain\":{},\"count\":{},\"mean\":{:.4},\"min_seen\":{:.4},\"max_seen\":{:.4},\"std_dev\":{:.4},\"drift\":{:.4},\"out_of_range\":{},\"status\":\"{}\",\"corrected\":[{}]}}",
            esc(&c.name), esc(&c.unit), c.offset, c.gain, c.count, c.mean, c.min_seen,
            c.max_seen, c.std_dev, c.drift, c.out_of_range, c.status, vals.join(","))
    }).collect();
    format!("{{\"channels_count\":{},\"samples\":{},\"out_of_range\":{},\"alerts\":{},\"channels\":[{}]}}",
        s.channels.len(), s.samples, s.out_of_range, s.alerts, chans.join(","))
}
