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
        .trim_end_matches(['f', 'F', 'd', 'D', 'u', 'U', 'l', 'L'])
        .to_string()
}

fn numeric(value: &Constant) -> Option<f64> {
    match value {
        Constant::Number(text) => canonical_number(text).parse::<f64>().ok(),
        _ => None,
    }
}

fn fold_unary(operator: &str, operand: &Constant) -> Option<Constant> {
    match operator {
        "!" => match operand {
            Constant::Boolean(value) => Some(Constant::Boolean(!value)),
            _ => None,
        },
        "+" => numeric(operand).map(|value| Constant::Number(value.to_string())),
        "-" => numeric(operand).map(|value| Constant::Number((-value).to_string())),
        _ => None,
    }
}

fn fold_binary(operator: &str, left: &Constant, right: &Constant) -> Option<Constant> {
    if let (Constant::Number(a), Constant::Number(b)) = (left, right) {
        if let (Ok(a_int), Ok(b_int)) = (canonical_number(a).parse::<i64>(), canonical_number(b).parse::<i64>()) {
            let integer = match operator {
                "+" => a_int.checked_add(b_int),
                "-" => a_int.checked_sub(b_int),
                "*" => a_int.checked_mul(b_int),
                "/" => a_int.checked_div(b_int),
                "%" => a_int.checked_rem(b_int),
                _ => None,
            };
            if let Some(value) = integer {
                return Some(Constant::Number(value.to_string()));
            }
        }
        let (a, b) = (canonical_number(a).parse::<f64>().ok()?, canonical_number(b).parse::<f64>().ok()?);
        return match operator {
            "+" => Some(Constant::Number((a + b).to_string())),
            "-" => Some(Constant::Number((a - b).to_string())),
            "*" => Some(Constant::Number((a * b).to_string())),
            "/" if b != 0.0 => Some(Constant::Number((a / b).to_string())),
            "%" if b != 0.0 => Some(Constant::Number((a % b).to_string())),
            "<" => Some(Constant::Boolean(a < b)),
            ">" => Some(Constant::Boolean(a > b)),
            "<=" => Some(Constant::Boolean(a <= b)),
            ">=" => Some(Constant::Boolean(a >= b)),
            "==" => Some(Constant::Boolean(a == b)),
            "!=" => Some(Constant::Boolean(a != b)),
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

/// Performs conservative, block-local constant folding and constant branch
/// simplification. It does not change control-flow edges beyond replacing a
/// branch with a jump when its condition is a known boolean constant.
pub fn optimize(module: &mut IrModule) {
    for function in &mut module.functions {
        for block in &mut function.blocks {
            let mut constants = HashMap::<ValueId, Constant>::new();
            for instruction in &mut block.instructions {
                let folded = match instruction {
                    Instruction::Constant { result, value } => {
                        constants.insert(*result, value.clone());
                        None
                    }
                    Instruction::Unary { result, operator, operand } => {
                        constants.get(operand).and_then(|value| fold_unary(operator, value))
                            .map(|value| (*result, value))
                    }
                    Instruction::Binary { result, operator, left, right } => {
                        constants.get(left).zip(constants.get(right))
                            .and_then(|(left, right)| fold_binary(operator, left, right))
                            .map(|value| (*result, value))
                    }
                    _ => None,
                };
                if let Some((result, value)) = folded {
                    *instruction = Instruction::Constant { result, value: value.clone() };
                    constants.insert(result, value);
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
    fn preserves_non_constant_expressions() {
        let module = optimized("عدد جمع(عدد الف، عدد ب) { بازگردان الف + ب؛ }");
        assert!(module.functions[0].blocks.iter().flat_map(|b| &b.instructions)
            .any(|i| matches!(i, Instruction::Binary { operator, .. } if operator == "+")));
    }
}
