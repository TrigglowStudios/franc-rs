//! The answers of the JavaScript library to the same texts (written by tools/generate.js).
use franc::{Detector, Languages};
use serde_json::Value;

fn check(name: &str, languages: Languages) {
    let cases: Vec<Value> = serde_json::from_str(include_str!("cases.json")).unwrap();
    for case in &cases {
        let options = &case["options"];
        let codes = |key: &str| -> Vec<String> {
            let codes = options[key].as_array().into_iter().flatten();
            codes.map(|code| code.as_str().unwrap().into()).collect()
        };
        let mut detector = Detector::new().languages(languages);
        detector = detector.only(codes("only")).ignore(codes("ignore"));
        if let Some(units) = options["minLength"].as_u64() {
            detector = detector.min_length(units as usize);
        }
        let text = case["text"].as_str().unwrap();
        let mut found = detector.detect_all(text);
        assert_eq!(detector.detect(text), found.first().map(|f| f.0));
        found.truncate(5);
        if found.is_empty() {
            found.push(("und", 1.0));
        }
        let expected = case[name].as_array().unwrap();
        let same = found.len() == expected.len()
            && found.iter().zip(expected).all(|((code, score), wanted)| {
                wanted[0] == *code && (score - wanted[1].as_f64().unwrap()).abs() < 1e-12
            });
        assert!(
            same,
            "{text:?} {options}\n rust: {found:?}\n   js: {expected:?}"
        );
    }
}

#[test]
fn answers_like_franc_min() {
    check("min", Languages::Min);
}

#[test]
#[cfg(feature = "common")]
fn answers_like_franc() {
    check("common", Languages::Common);
}

#[test]
#[cfg(feature = "all")]
fn answers_like_franc_all() {
    check("all", Languages::All);
}
