use ara1851::grafico::chart_svg;
use ara1851::json;
use ara1851::nucleo::{demo_result, plan, speed_kmh};
use ara1851::web::{handle, PAGE, PORT};

#[test]
fn demo_totals() {
    let r = demo_result();
    assert_eq!(r.rows.len(), 4);
    assert!((r.total_km - 13.9).abs() < 0.01);
    assert!(r.total_cost > 0.0);
}
#[test]
fn speeds() {
    assert_eq!(speed_kmh("scooter"), 18.0);
    assert_eq!(speed_kmh("bike"), 14.0);
}
#[test]
fn safety_notes_for_rain() {
    let r = demo_result();
    assert_eq!(r.safety_score, 80); // rain only
    assert!(r.notes.iter().any(|x| x.contains("Rain")));
}
#[test]
fn battery_shortfall_flagged() {
    let v = json::parse(r#"{"battery_percent":10,"range_km_full":20,"helmet":true,"segments":[{"label":"Far","km":15,"mode":"scooter","per_minute":0.5,"unlock":2}]}"#).unwrap();
    let r = plan(&v).unwrap();
    assert!(r.battery_remaining < 0.0);
    assert!(r.notes.iter().any(|x| x.contains("shortfall")));
}
#[test]
fn empty_segments_rejected() {
    let v = json::parse(r#"{"segments":[]}"#).unwrap();
    assert!(plan(&v).is_err());
}
#[test]
fn json_parser_roundtrip() {
    let v = json::parse(r#"{"a":[1,2.5,"x\u00e9",true,null]}"#).unwrap();
    assert_eq!(v.get("a").unwrap().as_arr().len(), 5);
    assert_eq!(v.get("a").unwrap().as_arr()[2].as_str(), "xé");
}
#[test]
fn deterministic_demo_and_chart() {
    assert_eq!(demo_result().to_json(), demo_result().to_json());
    assert_eq!(chart_svg(&demo_result()), chart_svg(&demo_result()));
}
#[test]
fn health_and_demo_endpoints() {
    let (code, _, body) = handle("GET", "/api/health", "");
    assert_eq!(code, 200);
    assert!(body.contains("\"agente\":\"ara1851\""));
    assert_eq!(PORT, 18510);
    let (code, _, body) = handle("GET", "/api/demo", "");
    assert_eq!(code, 200);
    assert!(body.contains("Riverside lane"));
}
#[test]
fn i18n_dictionaries_same_keys() {
    let start = PAGE.find("const I18N=").unwrap() + "const I18N=".len();
    let end = PAGE[start..].find(";\n").unwrap() + start;
    let d = json::parse(&PAGE[start..end]).unwrap();
    let keys = |lang: &str| {
        let mut ks: Vec<String> = match d.get(lang).unwrap() {
            json::Value::Obj(m) => m.keys().cloned().collect(),
            _ => panic!("not object"),
        };
        ks.sort();
        ks
    };
    assert_eq!(keys("en"), keys("pt"));
    assert_eq!(keys("en"), keys("es"));
    for token in [
        "data-lang=\"en\"",
        "data-lang=\"pt\"",
        "data-lang=\"es\"",
        "localStorage",
        "ara1851-lang",
    ] {
        assert!(PAGE.contains(token), "missing {token}");
    }
}
#[test]
fn readmes_exist_and_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("missing {f}"));
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(text.contains(other), "{f} does not link {other}");
        }
    }
}
