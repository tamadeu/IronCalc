#![allow(clippy::unwrap_used)]

use crate::{test::util::new_empty_model, Model};

pub fn new_german_empty_model<'a>() -> Model<'a> {
    Model::new_empty("model", "en", "UTC", "de").unwrap()
}

#[test]
fn german() {
    let mut model = new_german_empty_model();
    model._set("A1", "=WENN(1>2, 3, 4)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"4");
}

#[test]
fn french() {
    let mut model = new_empty_model();
    model._set("A1", "=IF(1>2, 3, 4)");
    model._set("B1", "=TRUE");
    model._set("C1", "=FALSE()");
    model._set("D1", "=FALSE");
    model.evaluate();
    model.set_language("fr").unwrap();
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"4");
    assert_eq!(model._get_formula("A1"), *"=SI(1>2,3,4)");
    assert_eq!(model._get_formula("B1"), *"=VRAI");
    assert_eq!(model._get_formula("C1"), *"=FAUX()");
    assert_eq!(model._get_formula("D1"), *"=FAUX");
    assert_eq!(model._get_text("B1"), *"VRAI");
    assert_eq!(model._get_text("C1"), *"FAUX");
    assert_eq!(model._get_text("D1"), *"FAUX");
}

#[test]
fn spanish() {
    let mut model = new_empty_model();
    model._set("A1", "=TRUE()");
    model.evaluate();
    model.set_language("es").unwrap();
    model._set("B1", "=TRUE()");
    model.evaluate();

    assert_eq!(model._get_formula("A1"), *"=VERDADERO()");
    assert_eq!(model._get_text("A1"), *"VERDADERO");
    assert_eq!(model._get_text("B1"), *"#¿NOMBRE?");
}

#[test]
fn portuguese() {
    let mut model = Model::new_empty("model", "pt", "UTC", "pt").unwrap();
    model._set("A1", "18.500,00");
    model._set("A2", "9200");
    model._set("A3", "=SOMA(A1:A2)");
    model._set("A4", "=SE(A1>A2; \"maior\"; \"menor\")");
    model._set("A5", "=MÉDIA(A1:A2)*1,5");
    model._set("A6", "=PROCX(9200; A1:A2; A1:A2)");
    model._set("A7", "=VERDADEIRO");
    model._set("A8", "=A1/0");
    model._set("A9", "=NÃOEXISTE(1)");
    model._set("A10", "=SEERRO(A8; \"erro\")");
    model._set("B1", "R$ 10,50");
    model._set("B2", "=B1*2");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"18.500,00");
    assert_eq!(model._get_text("A3"), *"27.700,00");
    assert_eq!(model._get_text("A4"), *"maior");
    assert_eq!(model._get_text("A5"), *"20.775,00");
    assert_eq!(model._get_text("A6"), *"9200");
    assert_eq!(model._get_text("A7"), *"VERDADEIRO");
    assert_eq!(model._get_text("A8"), *"#DIV/0!");
    assert_eq!(model._get_text("A9"), *"#NOME?");
    assert_eq!(model._get_text("A10"), *"erro");
    assert_eq!(model._get_formula("A3"), *"=SOMA(A1:A2)");
    assert_eq!(model._get_formula("A4"), *"=SE(A1>A2;\"maior\";\"menor\")");
    // Currency in the locale's own symbol is a number
    assert_eq!(model._get_text("B1"), *"R$10,50");
    assert_eq!(model._get_text("B2"), *"R$21,00");

    // The same formulas read in English after switching language
    model.set_language("en").unwrap();
    assert_eq!(model._get_formula("A3"), *"=SUM(A1:A2)");
    assert_eq!(model._get_formula("A6"), *"=XLOOKUP(9200;A1:A2;A1:A2)");
}

#[test]
fn portuguese_sheet_names() {
    let mut model = Model::new_empty("model", "pt", "UTC", "pt").unwrap();
    assert_eq!(model.workbook.get_worksheet_names(), ["Planilha1"]);
    model.new_sheet();
    assert_eq!(
        model.workbook.get_worksheet_names(),
        ["Planilha1", "Planilha2"]
    );
}
