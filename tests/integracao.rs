use ara1647::grafico::chart_svg;
use ara1647::json::parse_channels;
use ara1647::nucleo::{analyze, demo_channels, summary_json, Channel};
use ara1647::web::PAGE;

#[test]
fn demo_log_stats() {
    let s = analyze(&demo_channels()).unwrap();
    assert_eq!(s.channels.len(), 4);
    assert_eq!(s.samples, 28);
    assert_eq!(s.out_of_range, 0);
    let t = &s.channels[0];
    assert!((t.mean - 25.317).abs() < 0.01, "mean {}", t.mean);
    assert!((t.drift - 5.10).abs() < 0.01);
    assert_eq!(t.status, "ok");
}
#[test]
fn calibration_applied() {
    let c = Channel { name: "x".into(), unit: "u".into(), offset: 10.0, gain: 2.0,
        min: 0.0, max: 100.0, samples: vec![1.0, 2.0, 3.0] };
    let s = analyze(&[c]).unwrap();
    assert_eq!(s.channels[0].corrected, vec![12.0, 14.0, 16.0]);
    assert!((s.channels[0].mean - 14.0).abs() < 1e-9);
}
#[test]
fn out_of_range_alerts() {
    let c = Channel { name: "hot".into(), unit: "C".into(), offset: 0.0, gain: 1.0,
        min: 0.0, max: 30.0, samples: vec![20.0, 45.0] };
    let s = analyze(&[c]).unwrap();
    assert_eq!(s.out_of_range, 1); assert_eq!(s.alerts, 1);
    assert_eq!(s.channels[0].status, "alert");
}
#[test]
fn validation_errors() {
    assert!(analyze(&[]).is_err());
    let bad = Channel { name: "x".into(), unit: "u".into(), offset: 0.0, gain: 0.0,
        min: 0.0, max: 1.0, samples: vec![1.0] };
    assert!(analyze(&[bad]).is_err());
}
#[test]
fn parse_example_json() {
    let raw = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/sensores.json")).unwrap();
    let chans = parse_channels(&raw).unwrap();
    assert_eq!(chans.len(), 4);
    assert_eq!(chans[0].name, "temperature");
    assert_eq!(chans[0].samples.len(), 7);
    let s = analyze(&chans).unwrap();
    assert!(summary_json(&s).contains("\"channels_count\":4"));
}
#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("temperature"));
}
#[test]
fn page_trilingual() {
    for frag in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                 "localStorage.getItem(\"ara1647-lang\")||\"en\"",
                 "Data Logger Notebook", "Caderno de Registro de Dados",
                 "Cuaderno de Registro de Datos", "Sensor channel strips",
                 "Faixas de canais de sensores", "Franjas de canales de sensores"] {
        assert!(PAGE.contains(frag), "missing {frag}");
    }
    // Same i18n keys in the three dictionaries: count a few shared keys.
    for key in ["\"title\":", "\"subtitle\":", "\"hero\":", "\"analyze\":", "\"limits\":"] {
        assert_eq!(PAGE.matches(key).count(), 3, "key {key}");
    }
}
#[test]
fn readmes_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(format!("{}/{}", env!("CARGO_MANIFEST_DIR"), f)).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(txt.contains(other), "{f} missing link {other}");
        }
    }
}
