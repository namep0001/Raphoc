use std::collections::HashMap;

use crate::ir::{Constant, Instruction, IrModule, Terminator, ValueId};

fn canonical_number(text: &str) -> String {
    text.chars()
        .filter(|character| *character != '_')
        .map(|character| match character {
            '۰'..='۹' => char::from_u32('0' as u32 + (character as u32 - '۰' as u32)).unwrap(),
            '٠'..='٩' => char::from_u32('0' as u32 + (character as u32 - '٠' as u32)).unwrap(),
            '٫' => '.',
            other => other,
        })
        .collect::<String>()
}

fn number_parts(text: &str) -> (String, bool, bool) {
    let normalized = canonical_number(text);
    let suffix = normalized.chars().last();
    let is_float = matches!(suffix, Some('f' | 'F' | 'd' | 'D'));
    let is_double = matches!(suffix, Some('d' | 'D'));
    let number = if matches!(suffix, Some('f' | 'F' | 'd' | 'D' | 'u' | 'U' | 'l' | 'L')) {
        normalized[..normalized.len() - 1].to_string()
    } else {
        normalized
    };
    (number, is_float, is_double)
}

fn folded_number(value: f64, preserve_float: bool, preserve_double: bool) -> Constant {
    let suffix = if preserve_double { "d" } else if preserve_float { "f" } else { "" };
    Constant::Number(format!("{value}{suffix}"))
}

fn numeric(value: &Constant) -> Option<f64> {
    match value {
        Constant::Number(text) => number_parts(text).0.parse::<f64>().ok(),
        _ => None,
    }
}

fn fold_unary(operator: &str, operand: &Constant) -> Option<Constant> {
    match operator {
        "!" => match operand {
            Constant::Boolean(value) => Some(Constant::Boolean(!value)),
            _ => None,
        },
        "+" | "-" => {
            let (is_float_suffix, is_double_suffix) = match operand {
                Constant::Number(text) => {
                    let (_, is_float, is_double) = number_parts(text);
                    (is_float, is_double)
                }
                _ => (false, false),
            };
            if let Constant::Number(text) = operand {
                let (normalized, _, _) = number_parts(text);
                if !is_float_suffix {
                    if let Ok(integer) = normalized.parse::<i64>() {
                        return match operator {
                            "+" => Some(Constant::Number(integer.to_string())),
                            "-" => integer.checked_neg().map(|value| Constant::Number(value.to_string())),
                            _ => None,
                        };
                    }
                }
            }
            numeric(operand).map(|value| folded_number(
                if operator == "-" { -value } else { value },
                is_float_suffix,
                is_double_suffix,
            ))
        }
        _ => None,
    }
}
fn compare_integer_float(integer: i64, float: f64) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering;
    if float.is_nan() { return None; }
    if float >= 9_223_372_036_854_775_808.0 { return Some(Ordering::Less); }
    if float < -9_223_372_036_854_775_808.0 { return Some(Ordering::Greater); }
    let truncated = float.trunc() as i64;
    match integer.cmp(&truncated) {
        Ordering::Equal if float.fract() > 0.0 => Some(Ordering::Less),
        Ordering::Equal if float.fract() < 0.0 => Some(Ordering::Greater),
        ordering => Some(ordering),
    }
}

fn compare_numeric_constants(left: &str, right: &str) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering;
    let left = number_parts(left).0;
    let right = number_parts(right).0;
    if let (Ok(a), Ok(b)) = (left.parse::<i64>(), right.parse::<i64>()) {
        return Some(a.cmp(&b));
    }
    match (left.parse::<i64>(), right.parse::<i64>()) {
        (Ok(a), Ok(b)) => Some(a.cmp(&b)),
        (Ok(a), Err(_)) => compare_integer_float(a, right.parse::<f64>().ok()?),
        (Err(_), Ok(b)) => compare_integer_float(b, left.parse::<f64>().ok()?).map(Ordering::reverse),
        (Err(_), Err(_)) => left.parse::<f64>().ok()?.partial_cmp(&right.parse::<f64>().ok()?),
    }
}

fn fold_binary(operator: &str, left: &Constant, right: &Constant) -> Option<Constant> {
    if let (Constant::Number(a), Constant::Number(b)) = (left, right) {
        let (a_text, a_float_suffix, a_double_suffix) = number_parts(a);
        let (b_text, b_float_suffix, b_double_suffix) = number_parts(b);
        let integer_operator = matches!(operator, "+" | "-" | "*" | "/" | "%");
        if !a_float_suffix && !b_float_suffix {
        if let (Ok(a_int), Ok(b_int)) = (a_text.parse::<i64>(), b_text.parse::<i64>()) {
            if integer_operator {
                let value = match operator {
                    "+" => a_int.checked_add(b_int),
                    "-" => a_int.checked_sub(b_int),
                    "*" => a_int.checked_mul(b_int),
                    "/" => a_int.checked_div(b_int),
                    "%" => a_int.checked_rem(b_int),
                    _ => None,
                }?;
                return Some(Constant::Number(value.to_string()));
            }
        }
        }

        if matches!(operator, "<" | ">" | "<=" | ">=" | "==" | "!=") {
            let ordering = compare_numeric_constants(&a_text, &b_text);
            let result = match operator {
                "<" => ordering == Some(std::cmp::Ordering::Less),
                ">" => ordering == Some(std::cmp::Ordering::Greater),
                "<=" => ordering != Some(std::cmp::Ordering::Greater) && ordering.is_some(),
                ">=" => ordering != Some(std::cmp::Ordering::Less) && ordering.is_some(),
                "==" => ordering == Some(std::cmp::Ordering::Equal),
                "!=" => ordering != Some(std::cmp::Ordering::Equal),
                _ => unreachable!(),
            };
            return Some(Constant::Boolean(result));
        }

        let (a, b) = (a_text.parse::<f64>().ok()?, b_text.parse::<f64>().ok()?);
        return match operator {
            "+" => Some(folded_number(a + b, a_float_suffix || b_float_suffix, a_double_suffix || b_double_suffix)),
            "-" => Some(folded_number(a - b, a_float_suffix || b_float_suffix, a_double_suffix || b_double_suffix)),
            "*" => Some(folded_number(a * b, a_float_suffix || b_float_suffix, a_double_suffix || b_double_suffix)),
            "/" if b != 0.0 => Some(folded_number(a / b, a_float_suffix || b_float_suffix, a_double_suffix || b_double_suffix)),
            "%" if b != 0.0 => Some(folded_number(a % b, a_float_suffix || b_float_suffix, a_double_suffix || b_double_suffix)),
            _ => None,
        };
    }

    match (operator, left, right) {
        ("==" , Constant::String(a), Constant::String(b)) => Some(Constant::Boolean(a == b)),
        ("!=", Constant::String(a), Constant::String(b)) => Some(Constant::Boolean(a != b)),
        ("==", Constant::Boolean(a), Constant::Boolean(b)) => Some(Constant::Boolean(a == b)),
        ("!=", Constant::Boolean(a), Constant::Boolean(b)) => Some(Constant::Boolean(a != b)),
        ("&&", Constant::Boolean(a), Constant::Boolean(b)) => Some(Constant::Boolean(*a && *b)),
        ("||", Constant::Boolean(a), Constant::Boolean(b)) => Some(Constant::Boolean(*a || *b)),
        ("==", Constant::Null, Constant::Null) => Some(Constant::Boolean(true)),
        ("!=", Constant::Null, Constant::Null) => Some(Constant::Boolean(false)),
        _ => None,
    }
}

fn successors(terminator: &Terminator) -> Vec<usize> {
    match terminator {
        Terminator::Jump(target) => vec![*target],
        Terminator::Branch { then_block, else_block, .. } => vec![*then_block, *else_block],
        Terminator::Return(_) | Terminator::Unreachable => vec![],
    }
}

/// Removes blocks made unreachable by constant-branch simplification and
/// renumbers the remaining CFG while preserving its original block order.
fn remove_unreachable_blocks(function: &mut crate::ir::IrFunction) {
    let blocks_by_id: HashMap<usize, &crate::ir::BasicBlock> =
        function.blocks.iter().map(|block| (block.id, block)).collect();
    let mut reachable = std::collections::HashSet::new();
    let mut pending = vec![function.entry];

    while let Some(block_id) = pending.pop() {
        if !reachable.insert(block_id) {
            continue;
        }
        if let Some(block) = blocks_by_id.get(&block_id) {
            if let Some(terminator) = &block.terminator {
                pending.extend(successors(terminator));
            }
        }
    }

    let mut remap = HashMap::new();
    let mut next_id = 0usize;
    for block in &function.blocks {
        if reachable.contains(&block.id) {
            remap.insert(block.id, next_id);
            next_id += 1;
        }
    }

    function.blocks.retain(|block| reachable.contains(&block.id));
    for block in &mut function.blocks {
        block.id = remap[&block.id];
        if let Some(terminator) = &mut block.terminator {
            match terminator {
                Terminator::Jump(target) => *target = remap[target],
                Terminator::Branch { then_block, else_block, .. } => {
                    *then_block = remap[then_block];
                    *else_block = remap[else_block];
                }
                Terminator::Return(_) | Terminator::Unreachable => {}
            }
        }
    }
    function.entry = remap[&function.entry];
}

/// Discovers constants across the whole function. IR values are immutable
/// temporaries, so a value can be propagated across blocks when its definition
/// dominates its uses (the verifier enforces that condition).
fn discover_constants(function: &crate::ir::IrFunction) -> HashMap<ValueId, Constant> {
    let mut constants = HashMap::<ValueId, Constant>::new();
    let mut changed = true;

    while changed {
        changed = false;
        for block in &function.blocks {
            for instruction in &block.instructions {
                let folded = match instruction {
                    Instruction::Constant { result, value } => Some((*result, value.clone())),
                    Instruction::Unary { result, operator, operand } => constants
                        .get(operand)
                        .and_then(|value| fold_unary(operator, value))
                        .map(|value| (*result, value)),
                    Instruction::Binary { result, operator, left, right } => constants
                        .get(left)
                        .zip(constants.get(right))
                        .and_then(|(left, right)| fold_binary(operator, left, right))
                        .map(|value| (*result, value)),
                    _ => None,
                };

                if let Some((result, value)) = folded {
                    if constants.get(&result) != Some(&value) {
                        constants.insert(result, value);
                        changed = true;
                    }
                }
            }
        }
    }

    constants
}

/// Performs function-wide constant propagation, folds supported unary/binary
/// expressions, simplifies branches with known boolean conditions, and removes
/// blocks made unreachable by those branch simplifications.
pub fn optimize(module: &mut IrModule) {
    for function in &mut module.functions {
        let constants = discover_constants(function);

        for block in &mut function.blocks {
            for instruction in &mut block.instructions {
                let folded = match instruction {
                    Instruction::Unary { result, operator, operand } => constants
                        .get(operand)
                        .and_then(|value| fold_unary(operator, value))
                        .map(|value| (*result, value)),
                    Instruction::Binary { result, operator, left, right } => constants
                        .get(left)
                        .zip(constants.get(right))
                        .and_then(|(left, right)| fold_binary(operator, left, right))
                        .map(|value| (*result, value)),
                    _ => None,
                };

                if let Some((result, value)) = folded {
                    *instruction = Instruction::Constant { result, value };
                }
            }

            if let Some(Terminator::Branch { condition, then_block, else_block }) = block.terminator.clone() {
                if let Some(Constant::Boolean(value)) = constants.get(&condition) {
                    block.terminator = Some(Terminator::Jump(if *value { then_block } else { else_block }));
                }
            }
        }

        remove_unreachable_blocks(function);
    }
}

#[cfg(test)]
mod tests {
    use crate::{ir::{lower, Constant, Instruction, Terminator}, lexer::lex, parser::Parser};
    use super::optimize;

    fn optimized(source: &str) -> crate::ir::IrModule {
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        let mut module = lower(&program);
        optimize(&mut module);
        module
    }

    #[test]
    fn folds_integer_arithmetic() {
        let module = optimized("عدد پاسخ() { بازگردان (۲ + ۳) * ۴؛ }");
        assert!(module.functions[0].blocks.iter().flat_map(|b| &b.instructions)
            .any(|i| matches!(i, Instruction::Constant { value: Constant::Number(n), .. } if n == "20")));
    }
    #[test]
    fn folds_float_suffix_arithmetic_without_integer_truncation() {
        let module = optimized("عدد پاسخ() { بازگردان 5f / 2f؛ }");
        assert!(module.functions[0].blocks.iter().flat_map(|b| &b.instructions)
            .any(|i| matches!(i, Instruction::Constant { value: Constant::Number(n), .. } if n == "2.5f")));
    }
    #[test]
    fn preserves_double_suffix_when_folding() {
        let module = optimized("دوریز پاسخ() { بازگردان 5d / 2d؛ }");
        assert!(module.functions[0].blocks.iter().flat_map(|b| &b.instructions)
            .any(|i| matches!(i, Instruction::Constant { value: Constant::Number(n), .. } if n == "2.5d")));
    }
    #[test]
    fn preserves_double_precision_for_large_folded_values() {
        let module = optimized("دوریز پاسخ() { بازگردان 16777217d + 0d؛ }");
        assert!(module.functions[0].blocks.iter().flat_map(|b| &b.instructions)
            .any(|i| matches!(i, Instruction::Constant { value: Constant::Number(n), .. } if n == "16777217d")));
    }

    #[test]
    fn folds_boolean_conditions_and_branches() {
        let module = optimized("عدد پاسخ() { اگر (۱ < ۲) { بازگردان ۷؛ } وگرنه { بازگردان ۹؛ } }");
        assert!(module.functions[0].blocks.iter().any(|b| matches!(b.terminator, Some(Terminator::Jump(1)))));
    }

    #[test]
    fn removes_blocks_after_constant_branch_simplification() {
        let module = optimized("عدد پاسخ() { اگر (درست) { بازگردان ۷؛ } وگرنه { بازگردان ۹؛ } }");
        let function = &module.functions[0];
        assert_eq!(function.blocks.len(), 2);
        assert_eq!(function.entry, 0);
        assert!(function.blocks.iter().all(|block| {
            match block.terminator.as_ref().unwrap() {
                Terminator::Jump(target) => *target < function.blocks.len(),
                Terminator::Branch { then_block, else_block, .. } =>
                    *then_block < function.blocks.len() && *else_block < function.blocks.len(),
                _ => true,
            }
        }));
    }

    #[test]
    fn propagates_constants_across_basic_blocks() {
        let mut module = crate::ir::IrModule {
            struct_types: Vec::new(), functions: vec![crate::ir::IrFunction {
                name: "cross_block".into(),
                parameters: vec![],

                parameter_types: vec![],
                return_type: "void".into(),
                entry: 0,
                blocks: vec![
                    crate::ir::BasicBlock {
                        id: 0,
                        instructions: vec![
                            Instruction::Constant { result: 0, value: Constant::Number("6".into()) },
                            Instruction::Constant { result: 1, value: Constant::Number("7".into()) },
                        ],
                        terminator: Some(Terminator::Jump(1)),
                    },
                    crate::ir::BasicBlock {
                        id: 1,
                        instructions: vec![
                            Instruction::Binary { result: 2, operator: "*".into(), left: 0, right: 1 },
                            Instruction::Constant { result: 3, value: Constant::Boolean(true) },
                        ],
                        terminator: Some(Terminator::Branch { condition: 3, then_block: 2, else_block: 3 }),
                    },
                    crate::ir::BasicBlock {
                        id: 2,
                        instructions: vec![],
                        terminator: Some(Terminator::Return(None)),
                    },
                    crate::ir::BasicBlock {
                        id: 3,
                        instructions: vec![],
                        terminator: Some(Terminator::Return(None)),
                    },
                ],
            }],
        };

        optimize(&mut module);
        let function = &module.functions[0];
        assert!(function.blocks.iter().flat_map(|block| &block.instructions).any(
            |instruction| matches!(instruction, Instruction::Constant { result: 2, value: Constant::Number(value) } if value == "42")
        ));
        assert_eq!(function.blocks.len(), 3);
        assert!(function.blocks.iter().any(|block| matches!(block.terminator, Some(Terminator::Jump(1)))));
    }

    #[test]
    fn preserves_all_reachable_loop_blocks() {
        let module = optimized("عدد شمار() { عدد مقدار = ۰؛ تاوقتی (مقدار < ۳) { مقدار += ۱؛ } بازگردان مقدار؛ }");
        let function = &module.functions[0];
        assert!(function.blocks.len() >= 4);
        assert!(function.blocks.iter().any(|block| matches!(block.terminator, Some(Terminator::Branch { .. }))));
    }

    #[test]
    fn does_not_fold_division_by_zero() {
        let module = optimized("عدد پاسخ() { بازگردان ۱ / ۰؛ }");
        assert!(module.functions[0].blocks.iter().flat_map(|b| &b.instructions)
            .any(|i| matches!(i, Instruction::Binary { operator, .. } if operator == "/")));
    }



    #[test]
    fn folds_integer_unary_operations_without_f64_rounding() {
        let large = Constant::Number("9007199254740993".into());
        assert_eq!(super::fold_unary("+", &large), Some(Constant::Number("9007199254740993".into())));
        assert_eq!(super::fold_unary("-", &large), Some(Constant::Number("-9007199254740993".into())));
    }

    #[test]
    fn does_not_fold_negation_of_minimum_integer_as_a_float() {
        let minimum = Constant::Number("-9223372036854775808".into());
        assert_eq!(super::fold_unary("-", &minimum), None);
    }

    #[test]
    fn folds_large_integer_comparisons_without_f64_rounding() {
        let left = Constant::Number("9007199254740993".into());
        let right = Constant::Number("9007199254740992".into());
        assert_eq!(super::fold_binary(">", &left, &right), Some(Constant::Boolean(true)));
        assert_eq!(super::fold_binary("==", &left, &right), Some(Constant::Boolean(false)));
    }

    #[test]
    fn folds_mixed_integer_float_comparisons_exactly() {
        let integer = Constant::Number("9007199254740993".into());
        let rounded_float = Constant::Number("9007199254740992.0".into());
        assert_eq!(super::fold_binary(">", &integer, &rounded_float), Some(Constant::Boolean(true)));
        assert_eq!(super::fold_binary("==", &integer, &rounded_float), Some(Constant::Boolean(false)));
        assert_eq!(super::fold_binary("<", &Constant::Number("1".into()), &Constant::Number("1.5".into())), Some(Constant::Boolean(true)));
    }

    #[test]
    fn does_not_fold_overflowing_integer_arithmetic_through_float() {
        let maximum = Constant::Number("9223372036854775807".into());
        let one = Constant::Number("1".into());
        assert_eq!(super::fold_binary("+", &maximum, &one), None);
    }

    #[test]
    fn preserves_non_constant_expressions() {
        let module = optimized("عدد جمع(عدد الف، عدد ب) { بازگردان الف + ب؛ }");
        assert!(module.functions[0].blocks.iter().flat_map(|b| &b.instructions)
            .any(|i| matches!(i, Instruction::Binary { operator, .. } if operator == "+")));
    }
}
