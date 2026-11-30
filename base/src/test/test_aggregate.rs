#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn all_functions_on_a_range() {
    let mut model = new_empty_model();
    for (i, v) in [4, 8, 8, 2, 10].iter().enumerate() {
        model._set(&format!("A{}", i + 1), &v.to_string());
    }
    let cases = [
        ("1", "6.4"),
        ("2", "5"),
        ("3", "5"),
        ("4", "10"),
        ("5", "2"),
        ("6", "5120"),
        ("9", "32"),
        ("12", "8"),
        ("13", "8"),
    ];
    for (n, (code, _)) in cases.iter().enumerate() {
        model._set(
            &format!("B{}", n + 1),
            &format!("=AGGREGATE({code},6,A1:A5)"),
        );
    }
    model._set("C1", "=AGGREGATE(14,6,A1:A5,2)");
    model._set("C2", "=AGGREGATE(15,6,A1:A5,2)");
    model._set("C3", "=AGGREGATE(16,6,A1:A5,0.5)");
    model._set("C4", "=AGGREGATE(17,6,A1:A5,1)");
    model._set("C5", "=AGGREGATE(18,6,A1:A5,0.5)");
    model._set("C6", "=AGGREGATE(19,6,A1:A5,2)");
    model._set("C7", "=AGGREGATE(14,6,A1:A5,9)");
    model._set("C8", "=AGGREGATE(30,6,A1:A5)");
    model._set("C9", "=AGGREGATE(1,9,A1:A5)");
    model._set("C10", "=AGGREGATE(14,6,A1:A5)");
    model.evaluate();
    for (n, (_, want)) in cases.iter().enumerate() {
        assert_eq!(model._get_text(&format!("B{}", n + 1)), *want, "case {n}");
    }
    assert_eq!(model._get_text("C1"), *"8");
    assert_eq!(model._get_text("C2"), *"4");
    assert_eq!(model._get_text("C3"), *"8");
    assert_eq!(model._get_text("C4"), *"4");
    assert_eq!(model._get_text("C5"), *"8");
    assert_eq!(model._get_text("C6"), *"8");
    assert_eq!(model._get_text("C7"), *"#NUM!");
    assert_eq!(model._get_text("C8"), *"#VALUE!");
    assert_eq!(model._get_text("C9"), *"#VALUE!");
    assert_eq!(model._get_text("C10"), *"#ERROR!");
}

#[test]
fn options_skip_errors_and_nested_subtotals() {
    let mut model = new_empty_model();
    model._set("A1", "10");
    model._set("A2", "=1/0");
    model._set("A3", "20");
    model._set("A4", "=SUBTOTAL(9,A1:A3)");
    model._set("A5", "=AGGREGATE(9,6,A1:A3)");
    model._set("B1", "=AGGREGATE(9,4,A1:A3)");
    model._set("B2", "=AGGREGATE(9,6,A1:A3)");
    // 0 and 6 differ on nested: A4 and A5 are skipped with option 0 or 2.
    model._set("B3", "=AGGREGATE(9,2,A1:A5)");
    model._set("B4", "=AGGREGATE(9,6,A1:A5)");
    model._set("B5", "=AGGREGATE(2,6,A1:A3)");
    model.evaluate();
    assert_eq!(model._get_text("B1"), *"#DIV/0!");
    assert_eq!(model._get_text("B2"), *"30");
    assert_eq!(model._get_text("B3"), *"30");
    // A4 is an error (SUBTOTAL sees the #DIV/0!) and is skipped; A5 counts.
    assert_eq!(model._get_text("B4"), *"60");
    assert_eq!(model._get_text("B5"), *"2");
}

#[test]
fn text_identities() {
    let mut model = new_empty_model();
    model._set("A1", "=DBCS(\"abc\")");
    model._set("A2", "=JIS(\"abc\")");
    model._set("A3", "=PHONETIC(\"abc\")");
    model._set("A4", "=DBCS()");
    model.evaluate();
    assert_eq!(model._get_text("A1"), *"abc");
    assert_eq!(model._get_text("A2"), *"abc");
    assert_eq!(model._get_text("A3"), *"abc");
    assert_eq!(model._get_text("A4"), *"#ERROR!");
}

#[test]
fn hidden_rows_are_skipped_by_the_hidden_options() {
    let mut model = new_empty_model();
    for i in 1..=4 {
        model._set(&format!("A{i}"), &(i * 10).to_string());
    }
    model.set_row_hidden(0, 2, true).unwrap();
    model._set("B1", "=AGGREGATE(9,5,A1:A4)");
    model._set("B2", "=AGGREGATE(9,4,A1:A4)");
    model._set("B3", "=AGGREGATE(9,1,A1:A4)");
    model.evaluate();
    assert_eq!(model._get_text("B1"), *"80");
    assert_eq!(model._get_text("B2"), *"100");
    assert_eq!(model._get_text("B3"), *"80");
}
