//! AGGREGATE: SUBTOTAL's big sibling, with 19 functions and options to skip
//! hidden rows, errors and nested SUBTOTAL/AGGREGATE cells.

use crate::{
    calc_result::CalcResult,
    expressions::{
        parser::{ArrayNode, Node},
        token::Error,
        types::CellReferenceIndex,
    },
    functions::Function,
    model::Model,
};

/// A value collected from an argument.
enum Item {
    Num(f64),
    /// Text or a boolean in a range: counted by COUNTA, ignored otherwise.
    Other,
}

struct Options {
    skip_nested: bool,
    skip_hidden: bool,
    skip_errors: bool,
}

fn options_of(code: i32) -> Option<Options> {
    if !(0..=7).contains(&code) {
        return None;
    }
    Some(Options {
        skip_nested: code <= 3,
        skip_hidden: matches!(code, 1 | 3 | 5 | 7),
        skip_errors: matches!(code, 2 | 3 | 6 | 7),
    })
}

impl<'a> Model<'a> {
    fn aggregate_row_hidden(&self, sheet: u32, row: i32) -> bool {
        match self.workbook.worksheet(sheet) {
            Ok(ws) => ws.rows.iter().any(|r| r.r == row && r.hidden),
            Err(_) => false,
        }
    }

    fn aggregate_is_nested(&self, sheet: u32, row: i32, column: i32) -> bool {
        let Some(ws) = self.workbook.worksheets.get(sheet as usize) else {
            return false;
        };
        let Some(formula) = ws.cell(row, column).and_then(|c| c.get_formula()) else {
            return false;
        };
        let Some((node, _)) = self.parsed_formulas[sheet as usize].get(formula as usize) else {
            return false;
        };
        matches!(
            node.as_ref(),
            Node::FunctionKind {
                kind: Function::Subtotal | Function::Aggregate,
                ..
            }
        )
    }

    fn aggregate_collect(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
        options: &Options,
    ) -> Result<Vec<Item>, CalcResult> {
        let mut items = Vec::new();
        for arg in args {
            match self.evaluate_node_with_reference(arg, cell) {
                CalcResult::Number(f) => items.push(Item::Num(f)),
                CalcResult::Boolean(b) => items.push(Item::Num(if b { 1.0 } else { 0.0 })),
                CalcResult::String(_) => items.push(Item::Other),
                CalcResult::EmptyCell | CalcResult::EmptyArg => {}
                error @ CalcResult::Error { .. } if !options.skip_errors => return Err(error),
                CalcResult::Error { .. } => {}
                CalcResult::Range { left, right } => {
                    if left.sheet != right.sheet {
                        return Err(CalcResult::new_error(
                            Error::VALUE,
                            cell,
                            "Ranges are in different sheets".to_string(),
                        ));
                    }
                    let (max_row, max_column) = match self.workbook.worksheet(left.sheet) {
                        Ok(ws) => {
                            let d = ws.dimension();
                            (d.max_row, d.max_column)
                        }
                        Err(_) => (0, 0),
                    };
                    let last_row = right.row.min(max_row);
                    let last_column = right.column.min(max_column);
                    for row in left.row..=last_row {
                        if options.skip_hidden && self.aggregate_row_hidden(left.sheet, row) {
                            continue;
                        }
                        for column in left.column..=last_column {
                            if options.skip_nested
                                && self.aggregate_is_nested(left.sheet, row, column)
                            {
                                continue;
                            }
                            match self.evaluate_cell(CellReferenceIndex {
                                sheet: left.sheet,
                                row,
                                column,
                            }) {
                                CalcResult::Number(v) => items.push(Item::Num(v)),
                                CalcResult::Boolean(_) | CalcResult::String(_) => {
                                    items.push(Item::Other)
                                }
                                error @ CalcResult::Error { .. } if !options.skip_errors => {
                                    return Err(error)
                                }
                                _ => {}
                            }
                        }
                    }
                }
                CalcResult::Array(rows) => {
                    for row in rows {
                        for node in row {
                            match node {
                                ArrayNode::Number(v) => items.push(Item::Num(v)),
                                ArrayNode::Boolean(_) | ArrayNode::String(_) => {
                                    items.push(Item::Other)
                                }
                                ArrayNode::Error(error) => {
                                    if !options.skip_errors {
                                        return Err(CalcResult::new_error(
                                            error,
                                            cell,
                                            "Error in array".to_string(),
                                        ));
                                    }
                                }
                                ArrayNode::Empty => {}
                            }
                        }
                    }
                }
                CalcResult::Lambda(_) => {
                    return Err(CalcResult::new_error(
                        Error::VALUE,
                        cell,
                        "AGGREGATE does not take a lambda".to_string(),
                    ))
                }
            }
        }
        Ok(items)
    }

    pub(crate) fn fn_aggregate(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() < 3 {
            return CalcResult::new_args_number_error(cell);
        }
        let function = match self.get_number(&args[0], cell) {
            Ok(f) => f.trunc() as i32,
            Err(e) => return e,
        };
        let code = match self.get_number(&args[1], cell) {
            Ok(f) => f.trunc() as i32,
            Err(e) => return e,
        };
        let Some(options) = options_of(code) else {
            return CalcResult::new_error(Error::VALUE, cell, format!("Invalid option: {code}"));
        };
        if !(1..=19).contains(&function) {
            return CalcResult::new_error(
                Error::VALUE,
                cell,
                format!("Invalid function number: {function}"),
            );
        }
        let array_form = function >= 14;
        if array_form && args.len() != 4 {
            return CalcResult::new_args_number_error(cell);
        }
        let data_args = if array_form { &args[2..3] } else { &args[2..] };
        let items = match self.aggregate_collect(data_args, cell, &options) {
            Ok(i) => i,
            Err(e) => return e,
        };
        let counta = items.len();
        let mut values: Vec<f64> = items
            .iter()
            .filter_map(|i| match i {
                Item::Num(v) => Some(*v),
                Item::Other => None,
            })
            .collect();
        let n = values.len();
        let div = |message: &str| CalcResult::new_error(Error::DIV, cell, message.to_string());
        let num = |message: &str| CalcResult::new_error(Error::NUM, cell, message.to_string());
        let sum: f64 = values.iter().sum();
        let variance = |sample: bool| -> Option<f64> {
            let denominator = if sample { n as f64 - 1.0 } else { n as f64 };
            if n == 0 || denominator <= 0.0 {
                return None;
            }
            let mean = sum / n as f64;
            Some(values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / denominator)
        };
        match function {
            1 => {
                if n == 0 {
                    div("AGGREGATE: no numbers")
                } else {
                    CalcResult::Number(sum / n as f64)
                }
            }
            2 => CalcResult::Number(n as f64),
            3 => CalcResult::Number(counta as f64),
            4 => CalcResult::Number(values.iter().cloned().fold(f64::NEG_INFINITY, f64::max))
                .or_zero(n),
            5 => {
                CalcResult::Number(values.iter().cloned().fold(f64::INFINITY, f64::min)).or_zero(n)
            }
            6 => CalcResult::Number(if n == 0 { 0.0 } else { values.iter().product() }),
            7 => variance(true).map_or_else(
                || div("AGGREGATE: not enough numbers"),
                |v| CalcResult::Number(v.sqrt()),
            ),
            8 => variance(false).map_or_else(
                || div("AGGREGATE: not enough numbers"),
                |v| CalcResult::Number(v.sqrt()),
            ),
            9 => CalcResult::Number(sum),
            10 => variance(true)
                .map_or_else(|| div("AGGREGATE: not enough numbers"), CalcResult::Number),
            11 => variance(false)
                .map_or_else(|| div("AGGREGATE: not enough numbers"), CalcResult::Number),
            12 => {
                if n == 0 {
                    return num("AGGREGATE: no numbers");
                }
                values.sort_by(|a, b| a.total_cmp(b));
                let mid = n / 2;
                CalcResult::Number(if n % 2 == 1 {
                    values[mid]
                } else {
                    (values[mid - 1] + values[mid]) / 2.0
                })
            }
            13 => {
                // MODE.SNGL: the first value (in order of appearance) that repeats most.
                let mut best: Option<(usize, f64)> = None;
                for (i, v) in values.iter().enumerate() {
                    let count = values.iter().filter(|w| *w == v).count();
                    if count > 1 && best.is_none_or(|(c, _)| count > c) {
                        best = Some((count, *v));
                    }
                    let _ = i;
                }
                match best {
                    Some((_, v)) => CalcResult::Number(v),
                    None => CalcResult::new_error(
                        Error::NA,
                        cell,
                        "AGGREGATE: no repeated value".to_string(),
                    ),
                }
            }
            _ => {
                let k = match self.get_number(&args[3], cell) {
                    Ok(f) => f,
                    Err(e) => return e,
                };
                if n == 0 {
                    return num("AGGREGATE: no numbers");
                }
                values.sort_by(|a, b| a.total_cmp(b));
                match function {
                    14 | 15 => {
                        let k = k.ceil();
                        if k < 1.0 || k > n as f64 {
                            return num("AGGREGATE: k out of range");
                        }
                        let k = k as usize;
                        CalcResult::Number(if function == 14 {
                            values[n - k]
                        } else {
                            values[k - 1]
                        })
                    }
                    16 | 17 => {
                        let p = if function == 17 {
                            let q = k.trunc();
                            if !(0.0..=4.0).contains(&q) {
                                return num("AGGREGATE: quart must be 0 to 4");
                            }
                            q / 4.0
                        } else {
                            k
                        };
                        if !(0.0..=1.0).contains(&p) {
                            return num("AGGREGATE: k must be between 0 and 1");
                        }
                        let rank = p * (n - 1) as f64;
                        let low = rank.floor() as usize;
                        let high = (low + 1).min(n - 1);
                        CalcResult::Number(
                            values[low] + (rank - rank.floor()) * (values[high] - values[low]),
                        )
                    }
                    _ => {
                        let p = if function == 19 {
                            let q = k.trunc();
                            if !(1.0..=3.0).contains(&q) {
                                return num("AGGREGATE: quart must be 1 to 3");
                            }
                            q / 4.0
                        } else {
                            k
                        };
                        let rank = p * (n as f64 + 1.0);
                        if rank < 1.0 || rank > n as f64 {
                            return num("AGGREGATE: k out of range");
                        }
                        let low = rank.floor() as usize;
                        let high = low.min(n - 1);
                        CalcResult::Number(
                            values[low - 1]
                                + (rank - rank.floor()) * (values[high] - values[low - 1]),
                        )
                    }
                }
            }
        }
    }

    /// DBCS, JIS and PHONETIC only change text for East Asian locales: here they return it as is.
    pub(crate) fn fn_text_identity(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> CalcResult {
        if args.len() != 1 {
            return CalcResult::new_args_number_error(cell);
        }
        match self.get_string(&args[0], cell) {
            Ok(s) => CalcResult::String(s),
            Err(e) => e,
        }
    }
}

trait OrZero {
    fn or_zero(self, n: usize) -> CalcResult;
}

impl OrZero for CalcResult {
    /// MAX and MIN of nothing are 0.
    fn or_zero(self, n: usize) -> CalcResult {
        if n == 0 {
            CalcResult::Number(0.0)
        } else {
            self
        }
    }
}
