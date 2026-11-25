use std::cmp::Ordering;
use task::*;

fn viz(name: &str, json: String) {
    if let Ok(dir) = std::env::var("VIZ_OUT") {
        let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{name}.json")), json);
    }
}

fn join(v: &[f32]) -> String {
    v.iter()
        .map(|x| if x.is_finite() { format!("{x:.3}") } else { "null".into() })
        .collect::<Vec<_>>()
        .join(",")
}

#[test]
fn parse_ignores_whitespace_and_line_endings() {
    assert_eq!(parse_reading("2.5"), Ok(2.5));
    assert_eq!(parse_reading("  2.50 \n"), Ok(2.5), "spaces and \\n must be trimmed");
    assert_eq!(parse_reading("-0.125\r\n"), Ok(-0.125), "Windows terminals send \\r\\n");
    assert_eq!(parse_reading("\t3\n"), Ok(3.0), "an integer is a valid f32 reading");
}

#[test]
fn parse_rejects_garbage() {
    assert!(parse_reading("2,6").is_err(), "a decimal comma is not a valid f32");
    assert!(parse_reading("abc").is_err(), "letters are not a number");
    assert!(parse_reading("").is_err(), "an empty line is not a number");
    assert!(parse_reading("   \r\n").is_err(), "a line of only whitespace is not a number");
    assert!(parse_reading("2.5 kg").is_err(), "units are not part of the number");
}

#[test]
fn compare_uses_a_tolerance_band() {
    assert_eq!(compare_reading(2.31, 2.5, 0.05), Ordering::Less, "2.31 is below 2.45");
    assert_eq!(compare_reading(2.70, 2.5, 0.05), Ordering::Greater, "2.70 is above 2.55");
    assert_eq!(compare_reading(2.52, 2.5, 0.05), Ordering::Equal, "2.52 is inside 2.5 ± 0.05");
    assert_eq!(compare_reading(2.5, 2.5, 0.0), Ordering::Equal, "zero tolerance: an exact match is Equal");
}

#[test]
fn compare_band_edges_count_as_equal() {
    // 0.25, 2.25, 2.5 and 2.75 are exact in binary, so these edges are exact
    assert_eq!(compare_reading(2.25, 2.5, 0.25), Ordering::Equal, "the lower edge is inside the band");
    assert_eq!(compare_reading(2.75, 2.5, 0.25), Ordering::Equal, "the upper edge is inside the band");
    assert_eq!(compare_reading(-1.0, 0.0, 0.5), Ordering::Less, "negative readings work too");
}

#[test]
fn respond_replies_like_the_wizard() {
    assert_eq!(respond("2.31\n", 2.5, 0.05), "too low");
    assert_eq!(respond(" 2.70 ", 2.5, 0.05), "too high");
    assert_eq!(respond("2.52\r\n", 2.5, 0.05), "ok");
    assert_eq!(respond("2,6", 2.5, 0.05), "invalid", "unparsable input is invalid");
    assert_eq!(respond("", 2.5, 0.05), "invalid", "an empty line is invalid");
}

#[test]
fn respond_rejects_nan_and_infinity() {
    assert_eq!(respond("nan", 2.5, 0.05), "invalid", "\"nan\" parses as f32::NAN, but it is not a reading");
    assert_eq!(respond("inf", 2.5, 0.05), "invalid", "\"inf\" parses as infinity, but it is not a reading");
    assert_eq!(respond("-infinity", 2.5, 0.05), "invalid", "negative infinity is not a reading");
}

#[test]
fn wizard_keeps_asking_until_in_tolerance() {
    let session = ["2.31\n", "2,6\n", "2.70\n", "\n", "2.52\n", "2.50\n"];
    let readings: Vec<f32> = session
        .iter()
        .map(|l| l.trim().parse::<f32>().unwrap_or(f32::NAN))
        .collect();
    let result = run_wizard(&session, 2.5, 0.05);
    viz(
        "1_session",
        format!(
            r#"{{"kind":"plot","title":"Operator session, your wizard returned {result:?} (0 = invalid line)","xLabel":"input line","yLabel":"reading (kg)","series":[{{"name":"typed reading","data":[{}]}}],"hlines":[{{"y":2.55,"label":"+tol"}},{{"y":2.5,"label":"target"}},{{"y":2.45,"label":"-tol"}}]}}"#,
            join(&readings)
        ),
    );
    assert_eq!(result, Ok(5), "the 5th line (2.52) is the first in tolerance; invalid lines count too");
    assert_eq!(run_wizard(&["2.5"], 2.5, 0.05), Ok(1), "in tolerance on the first try");
}

#[test]
fn wizard_aborts_on_q() {
    assert_eq!(
        run_wizard(&["2.31", " q \n", "2.50"], 2.5, 0.05),
        Err("aborted"),
        "q stops the session, even if a good reading follows"
    );
    assert_eq!(
        run_wizard(&["quit"], 2.5, 0.05),
        Err("no input"),
        "only a bare q aborts; \"quit\" is just invalid input"
    );
}

#[test]
fn wizard_reports_running_out_of_input() {
    assert_eq!(run_wizard(&[], 2.5, 0.05), Err("no input"), "no lines at all");
    assert_eq!(run_wizard(&["2.0", "nan", "3.0"], 2.5, 0.05), Err("no input"), "nothing was in tolerance");
}
