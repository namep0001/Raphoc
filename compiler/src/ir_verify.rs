use std::collections::{HashMap, HashSet};

use crate::ir::{BasicBlock, BlockId, Instruction, IrFunction, IrModule, Terminator, ValueId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrVerificationError {
    pub function: String,
    pub message: String,
}

fn instruction_result(instruction: &Instruction) -> Option<ValueId> {
    match instruction {
        Instruction::Constant { result, .. }
        | Instruction::Load { result, .. }
        | Instruction::LoadThis { result }
        | Instruction::Unary { result, .. }
        | Instruction::Binary { result, .. }
        | Instruction::NewObject { result, .. }
        | Instruction::GetField { result, .. }
        | Instruction::GetFieldRef { result, .. }
        | Instruction::Call { result, .. }
        | Instruction::CallIndirect { result, .. }
        | Instruction::MakeArray { result, .. }
        | Instruction::GetIndex { result, .. } => Some(*result),
        Instruction::Store { .. } | Instruction::SetField { .. } | Instruction::SetIndex { .. } => None,
    }
}

fn instruction_uses(instruction: &Instruction) -> Vec<ValueId> {
    match instruction {
        Instruction::Constant { .. } | Instruction::Load { .. } | Instruction::LoadThis { .. } => vec![],
        Instruction::Store { value, .. } => vec![*value],
        Instruction::Unary { operand, .. } => vec![*operand],
        Instruction::Binary { left, right, .. } => vec![*left, *right],
        Instruction::NewObject { arguments, .. } | Instruction::MakeArray { elements: arguments, .. } => arguments.clone(),
        Instruction::GetField { object, .. } | Instruction::GetFieldRef { object, .. } => vec![*object],
        Instruction::SetField { object, value, .. } => vec![*object, *value],
        Instruction::Call { receiver, arguments, .. } => receiver.iter().copied().chain(arguments.iter().copied()).collect(),
        Instruction::CallIndirect { callee, arguments, .. } => std::iter::once(*callee).chain(arguments.iter().copied()).collect(),
        Instruction::GetIndex { target, index, .. } => vec![*target, *index],
        Instruction::SetIndex { target, index, value } => vec![*target, *index, *value],
    }
}

fn terminator_uses(terminator: &Terminator) -> Vec<ValueId> {
    match terminator {
        Terminator::Return(value) => value.iter().copied().collect(),
        Terminator::Branch { condition, .. } => vec![*condition],
        Terminator::Jump(_) | Terminator::Unreachable => vec![],
    }
}

fn successors(terminator: &Terminator) -> Vec<BlockId> {
    match terminator {
        Terminator::Jump(target) => vec![*target],
        Terminator::Branch { then_block, else_block, .. } => vec![*then_block, *else_block],
        Terminator::Return(_) | Terminator::Unreachable => vec![],
    }
}

fn reachable_blocks(entry: BlockId, blocks: &HashMap<BlockId, &BasicBlock>) -> HashSet<BlockId> {
    let mut reachable = HashSet::new();
    let mut pending = vec![entry];
    while let Some(id) = pending.pop() {
        if !reachable.insert(id) { continue; }
        if let Some(block) = blocks.get(&id) {
            if let Some(terminator) = &block.terminator {
                pending.extend(successors(terminator));
            }
        }
    }
    reachable
}

fn dominators(
    entry: BlockId,
    reachable: &HashSet<BlockId>,
    predecessors: &HashMap<BlockId, Vec<BlockId>>,
) -> HashMap<BlockId, HashSet<BlockId>> {
    let mut result = HashMap::new();
    for block in reachable {
        result.insert(
            *block,
            if *block == entry { HashSet::from([entry]) } else { reachable.clone() },
        );
    }

    loop {
        let mut changed = false;
        for block in reachable.iter().copied().filter(|block| *block != entry) {
            // Unreachable predecessors cannot participate in the dominator
            // relation of a reachable block. Ignore them before intersecting
            // predecessor dominator sets.
            let incoming: Vec<BlockId> = predecessors
                .get(&block)
                .into_iter()
                .flatten()
                .copied()
                .filter(|predecessor| reachable.contains(predecessor))
                .collect();
            let mut next = if let Some(first) = incoming.first() {
                result.get(first).cloned().unwrap_or_default()
            } else {
                HashSet::new()
            };
            for predecessor in incoming.iter().skip(1) {
                if let Some(dom) = result.get(predecessor) {
                    next.retain(|candidate| dom.contains(candidate));
                } else {
                    next.clear();
                }
            }
            next.insert(block);
            if result.get(&block) != Some(&next) {
                result.insert(block, next);
                changed = true;
            }
        }
        if !changed { break; }
    }
    result
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KnownType { Int, Float, Double, String, Character, Boolean, Null, Void }

fn known_number_type(value: &str) -> KnownType {
    let normalized: String = value.chars().map(|character| match character {
        '۰'..='۹' => char::from_u32('0' as u32 + (character as u32 - '۰' as u32)).unwrap_or(character),
        '٠'..='٩' => char::from_u32('0' as u32 + (character as u32 - '٠' as u32)).unwrap_or(character),
        '٫' => '.',
        other => other,
    }).collect();
    let lower = normalized.to_ascii_lowercase();
    if lower.starts_with("0x") || lower.starts_with("0b") || lower.starts_with("0o") {
        KnownType::Int
    } else if lower.ends_with('d') { KnownType::Double }
    else if lower.ends_with('f') || lower.contains('.') || lower.contains('e') { KnownType::Float }
    else { KnownType::Int }
}

fn known_type_from_name(name: &str) -> Option<KnownType> {
    match name.trim() {
        "int" | "عدد" => Some(KnownType::Int),
        "float" | "اعشاری" => Some(KnownType::Float),
        "double" | "دوریز" => Some(KnownType::Double),
        "string" | "رشته" => Some(KnownType::String),
        "char" | "نویسه" => Some(KnownType::Character),
        "bool" | "درست‌نما" => Some(KnownType::Boolean),
        "void" | "تهی" => Some(KnownType::Void),
        _ => None,
    }
}

fn is_numeric_type(ty: KnownType) -> bool {
    matches!(ty, KnownType::Int | KnownType::Float | KnownType::Double)
}
 
fn known_type_matches_parameter(ty: KnownType, parameter_type: &str) -> Option<bool> {
    match parameter_type.trim() {
        "int" | "عدد" => Some(ty == KnownType::Int),
        "float" | "اعشاری" => Some(matches!(ty, KnownType::Int | KnownType::Float)),
        "double" | "دوریز" => Some(is_numeric_type(ty)),
        "string" | "رشته" => Some(matches!(ty, KnownType::String | KnownType::Null)),
        "char" | "نویسه" => Some(ty == KnownType::Character),
        "bool" | "درست‌نما" => Some(ty == KnownType::Boolean),
        _ => None,
    }
}

fn merge_known_types(left: KnownType, right: KnownType) -> Option<KnownType> {
    if left == right { return Some(left); }
    if is_numeric_type(left) && is_numeric_type(right) {
        return Some(if left == KnownType::Double || right == KnownType::Double {
            KnownType::Double
        } else if left == KnownType::Float || right == KnownType::Float {
            KnownType::Float
        } else {
            KnownType::Int
        });
    }
    if (left == KnownType::Null && right == KnownType::String)
        || (right == KnownType::Null && left == KnownType::String)
    {
        return Some(KnownType::String);
    }
    None
}

fn known_value_types(
    function: &IrFunction,
    signatures: &HashMap<String, Vec<(usize, Vec<String>, String)>>,
) -> (HashMap<ValueId, KnownType>, HashMap<ValueId, KnownType>) {
    let mut types = HashMap::new();
    let mut stores = HashMap::<String, Vec<ValueId>>::new();
    let mut loads = Vec::<(ValueId, String)>::new();
    let mut array_elements = HashMap::<ValueId, KnownType>::new();
    let mut array_stores = HashMap::<String, Vec<ValueId>>::new();
    let mut array_loads = Vec::<(ValueId, String)>::new();

    for block in &function.blocks {
        for instruction in &block.instructions {
            match instruction {
                Instruction::Constant { result, value } => {
                    let ty = match value {
                        crate::ir::Constant::Number(number) => known_number_type(number),
                        crate::ir::Constant::String(_) => KnownType::String,
                        crate::ir::Constant::Character(_) => KnownType::Character,
                        crate::ir::Constant::Boolean(_) => KnownType::Boolean,
                        crate::ir::Constant::Null => KnownType::Null,
                    };
                    types.insert(*result, ty);
                }
                Instruction::Store { name, value } => {
                    stores.entry(name.clone()).or_default().push(*value);
                    array_stores.entry(name.clone()).or_default().push(*value);
                }
                Instruction::Load { result, name } => {
                    loads.push((*result, name.clone()));
                    array_loads.push((*result, name.clone()));
                }
                Instruction::MakeArray { result, elements } => {
                    let known: Vec<KnownType> = elements.iter().filter_map(|value| types.get(value).copied()).collect();
                    if let Some(first) = known.first().copied() {
                        let mut merged = Some(first);
                        for next in known.iter().copied().skip(1) {
                            merged = merged.and_then(|current| merge_known_types(current, next));
                        }
                        if let Some(element_type) = merged { array_elements.insert(*result, element_type); }
                    }
                }
                Instruction::Call { result, callee, receiver: None, arguments, .. } => {
                    let return_type = if let Some(candidates) = signatures.get(callee) {
                        let matching: Vec<_> = candidates.iter()
                            .filter(|(arity, _, _)| *arity == arguments.len())
                            .collect();
                        if matching.len() == 1 {
                            known_type_from_name(&matching[0].2)
                        } else {
                            None
                        }
                    } else if matches!(callee.as_str(), "Print" | "print" | "println" | "چاپ") {
                        Some(KnownType::Void)
                    } else {
                        None
                    };
                    if let Some(ty) = return_type { types.insert(*result, ty); }
                }
                _ => {}
            }
        }
    }

    // Infer local types only when every store to that name is known and all
    // stored types can be merged. This deliberately stays conservative because
    // the current IR does not preserve lexical-scope identities.
    for _ in 0..=function.blocks.iter().map(|block| block.instructions.len()).sum::<usize>() {
        let mut inferred_locals = HashMap::<String, KnownType>::new();
        for (name, values) in &stores {
            let Some(mut merged) = values.first().and_then(|value| types.get(value)).copied() else {
                continue;
            };
            let mut valid = true;
            for value in values.iter().skip(1) {
                let Some(next) = types.get(value).copied() else {
                    valid = false;
                    break;
                };
                let Some(promoted) = merge_known_types(merged, next) else {
                    valid = false;
                    break;
                };
                merged = promoted;
            }
            if valid { inferred_locals.insert(name.clone(), merged); }
        }

        let mut changed = false;
        for (result, name) in &loads {
            if let Some(ty) = inferred_locals.get(name) {
                if types.insert(*result, *ty) != Some(*ty) { changed = true; }
            }
        }
        if !changed { break; }
    }

    // Revisit array literals after local scalar inference. Elements may be
    // local loads whose primitive types were unavailable during the first scan.
    for block in &function.blocks {
        for instruction in &block.instructions {
            if let Instruction::MakeArray { result, elements } = instruction {
                let known: Vec<KnownType> = elements.iter()
                    .filter_map(|value| types.get(value).copied())
                    .collect();
                if let Some(first) = known.first().copied() {
                    let mut merged = Some(first);
                    for next in known.iter().copied().skip(1) {
                        merged = merged.and_then(|current| merge_known_types(current, next));
                    }
                    if let Some(element_type) = merged {
                        array_elements.insert(*result, element_type);
                    } else {
                        array_elements.remove(result);
                    }
                }
            }
        }
    }

    // Preserve array element metadata across local stores and loads. Infer a
    // local array's element type only when every store is a known array and all
    // element types can be merged without guessing.
    let mut local_array_elements = HashMap::<String, KnownType>::new();
    for (name, values) in &array_stores {
        let Some(first) = values.first().and_then(|value| array_elements.get(value)).copied() else {
            continue;
        };
        let mut merged = Some(first);
        for value in values.iter().skip(1) {
            let Some(next) = array_elements.get(value).copied() else {
                merged = None;
                break;
            };
            merged = merged.and_then(|current| merge_known_types(current, next));
        }
        if let Some(element_type) = merged {
            local_array_elements.insert(name.clone(), element_type);
        }
    }
    for (result, name) in &array_loads {
        if let Some(element_type) = local_array_elements.get(name) {
            array_elements.insert(*result, *element_type);
        }
    }

    // Propagate array element types through indexed reads after local aliases
    // have been resolved.
    for block in &function.blocks {
        for instruction in &block.instructions {
            if let Instruction::GetIndex { result, target, .. } = instruction {
                if let Some(element_type) = array_elements.get(target).copied() {
                    types.insert(*result, element_type);
                }
            }
        }
    }

    // Propagate types through value-producing operations after local loads
    // have been inferred. This lets return and call checks catch invalid
    // expressions such as returning a String + Int expression from an Int method.
    let instruction_count = function.blocks.iter().map(|block| block.instructions.len()).sum::<usize>();
    for _ in 0..=instruction_count {
        let mut changed = false;
        for block in &function.blocks {
            for instruction in &block.instructions {
                let inferred = match instruction {
                    Instruction::Unary { operator, operand, .. } => types.get(operand).copied().and_then(|ty| {
                        match operator.as_str() {
                            "!" if ty == KnownType::Boolean => Some(KnownType::Boolean),
                            "+" | "-" if is_numeric_type(ty) => Some(ty),
                            "~" if ty == KnownType::Int => Some(KnownType::Int),
                            _ => None,
                        }
                    }),
                    Instruction::Binary { operator, left, right, .. } => {
                        let left = types.get(left).copied();
                        let right = types.get(right).copied();
                        match operator.as_str() {
                            "&&" | "||" if left == Some(KnownType::Boolean) && right == Some(KnownType::Boolean) => Some(KnownType::Boolean),
                            "==" | "!=" | "<" | ">" | "<=" | ">=" if left.is_some() && right.is_some() => Some(KnownType::Boolean),
                            "+" if left == Some(KnownType::String) || right == Some(KnownType::String) => Some(KnownType::String),
                            "&" | "|" | "^" | "<<" | ">>" if left == Some(KnownType::Int) && right == Some(KnownType::Int) => Some(KnownType::Int),
                            "+" | "-" | "*" | "/" | "%" => left.zip(right).and_then(|(a, b)| {
                                if is_numeric_type(a) && is_numeric_type(b) { merge_known_types(a, b) } else { None }
                            }),
                            _ => None,
                        }
                    }
                    _ => None,
                };
                if let Some(ty) = inferred {
                    if let Some(result) = instruction_result(instruction) {
                        if types.insert(result, ty) != Some(ty) { changed = true; }
                    }
                }
            }
        }
        if !changed { break; }
    }

    // Complete a second inference pass for arrays whose elements are
    // expression results. The first array scan intentionally runs before
    // expression propagation; this pass closes that dependency in the other
    // direction without inventing types for unknown elements.
    for block in &function.blocks {
        for instruction in &block.instructions {
            if let Instruction::MakeArray { result, elements } = instruction {
                let Some(first) = elements.first().and_then(|value| types.get(value)).copied() else {
                    continue;
                };
                let mut merged = Some(first);
                for value in elements.iter().skip(1) {
                    let Some(next) = types.get(value).copied() else {
                        merged = None;
                        break;
                    };
                    merged = merged.and_then(|current| merge_known_types(current, next));
                }
                if let Some(element_type) = merged {
                    array_elements.insert(*result, element_type);
                } else {
                    array_elements.remove(result);
                }
            }
        }
    }

    // Refresh local array aliases after expression and array-literal inference.
    let mut local_array_elements = HashMap::<String, KnownType>::new();
    for (name, values) in &array_stores {
        let Some(first) = values.first().and_then(|value| array_elements.get(value)).copied() else {
            continue;
        };
        let mut merged = Some(first);
        for value in values.iter().skip(1) {
            let Some(next) = array_elements.get(value).copied() else {
                merged = None;
                break;
            };
            merged = merged.and_then(|current| merge_known_types(current, next));
        }
        if let Some(element_type) = merged {
            local_array_elements.insert(name.clone(), element_type);
        }
    }
    for (result, name) in &array_loads {
        if let Some(element_type) = local_array_elements.get(name) {
            array_elements.insert(*result, *element_type);
        }
    }
    // Iterate the dependent inference stages to a bounded fixpoint. A type
    // learned by an indexed read can flow into an expression, then into a new
    // array literal, another indexed read, and finally a local load.
    for _ in 0..=instruction_count {
        let mut changed = false;

        // Resolve top-level overload return types once argument values become
        // known. Arity alone is insufficient when overloads share a parameter
        // count but differ by primitive parameter types.
        for block in &function.blocks {
            for instruction in &block.instructions {
                if let Instruction::Call { result, callee, receiver: None, arguments } = instruction {
                    if let Some(candidates) = signatures.get(callee) {
                        let matching: Vec<_> = candidates.iter().filter(|(arity, parameter_types, _)| {
                            *arity == arguments.len()
                                && parameter_types.len() == arguments.len()
                                && arguments.iter().zip(parameter_types).all(|(argument, parameter_type)| {
                                    types.get(argument).copied()
                                        .and_then(|ty| known_type_matches_parameter(ty, parameter_type))
                                        == Some(true)
                                })
                        }).collect();
                        if matching.len() == 1 {
                            if let Some(return_type) = known_type_from_name(&matching[0].2) {
                                if types.insert(*result, return_type) != Some(return_type) {
                                    changed = true;
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut inferred_locals = HashMap::<String, KnownType>::new();
        for (name, values) in &stores {
            let Some(mut merged) = values.first().and_then(|value| types.get(value)).copied() else {
                continue;
            };
            let mut valid = true;
            for value in values.iter().skip(1) {
                let Some(next) = types.get(value).copied() else {
                    valid = false;
                    break;
                };
                let Some(promoted) = merge_known_types(merged, next) else {
                    valid = false;
                    break;
                };
                merged = promoted;
            }
            if valid { inferred_locals.insert(name.clone(), merged); }
        }
        for (result, name) in &loads {
            if let Some(ty) = inferred_locals.get(name) {
                if types.insert(*result, *ty) != Some(*ty) { changed = true; }
            }
        }

        for block in &function.blocks {
            for instruction in &block.instructions {
                let inferred = match instruction {
                    Instruction::Unary { operator, operand, .. } => types.get(operand).copied().and_then(|ty| {
                        match operator.as_str() {
                            "!" if ty == KnownType::Boolean => Some(KnownType::Boolean),
                            "+" | "-" if is_numeric_type(ty) => Some(ty),
                            _ => None,
                        }
                    }),
                    Instruction::Binary { operator, left, right, .. } => {
                        let left = types.get(left).copied();
                        let right = types.get(right).copied();
                        match operator.as_str() {
                            "&&" | "||" if left == Some(KnownType::Boolean) && right == Some(KnownType::Boolean) => Some(KnownType::Boolean),
                            "==" | "!=" | "<" | ">" | "<=" | ">=" if left.is_some() && right.is_some() => Some(KnownType::Boolean),
                            "+" if left == Some(KnownType::String) || right == Some(KnownType::String) => Some(KnownType::String),
                            "+" | "-" | "*" | "/" | "%" => left.zip(right).and_then(|(a, b)| {
                                if is_numeric_type(a) && is_numeric_type(b) { merge_known_types(a, b) } else { None }
                            }),
                            _ => None,
                        }
                    }
                    _ => None,
                };
                if let (Some(ty), Some(result)) = (inferred, instruction_result(instruction)) {
                    if types.insert(result, ty) != Some(ty) { changed = true; }
                }
            }
        }

        for block in &function.blocks {
            for instruction in &block.instructions {
                if let Instruction::MakeArray { result, elements } = instruction {
                    let Some(first) = elements.first().and_then(|value| types.get(value)).copied() else {
                        if array_elements.remove(result).is_some() { changed = true; }
                        continue;
                    };
                    let mut merged = Some(first);
                    for value in elements.iter().skip(1) {
                        let Some(next) = types.get(value).copied() else {
                            merged = None;
                            break;
                        };
                        merged = merged.and_then(|current| merge_known_types(current, next));
                    }
                    if let Some(element_type) = merged {
                        if array_elements.insert(*result, element_type) != Some(element_type) { changed = true; }
                    } else if array_elements.remove(result).is_some() {
                        changed = true;
                    }
                }
            }
        }

        let mut local_array_elements = HashMap::<String, KnownType>::new();
        for (name, values) in &array_stores {
            let Some(first) = values.first().and_then(|value| array_elements.get(value)).copied() else {
                continue;
            };
            let mut merged = Some(first);
            for value in values.iter().skip(1) {
                let Some(next) = array_elements.get(value).copied() else {
                    merged = None;
                    break;
                };
                merged = merged.and_then(|current| merge_known_types(current, next));
            }
            if let Some(element_type) = merged {
                local_array_elements.insert(name.clone(), element_type);
            }
        }
        for (result, name) in &array_loads {
            if let Some(element_type) = local_array_elements.get(name) {
                if array_elements.insert(*result, *element_type) != Some(*element_type) { changed = true; }
            }
        }
        for block in &function.blocks {
            for instruction in &block.instructions {
                if let Instruction::GetIndex { result, target, .. } = instruction {
                    if let Some(element_type) = array_elements.get(target).copied() {
                        if types.insert(*result, element_type) != Some(element_type) { changed = true; }
                    }
                }
            }
        }

        if !changed { break; }
    }

    (types, array_elements)
}

fn verify_known_operand_types(
    function: &IrFunction,
    types: &HashMap<ValueId, KnownType>,
    array_elements: &HashMap<ValueId, KnownType>,
) -> Result<(), IrVerificationError> {
    let fail = |message: String| IrVerificationError { function: function.name.clone(), message };
    for block in &function.blocks {
        for instruction in &block.instructions {
            for used in instruction_uses(instruction) {
                if types.get(&used) == Some(&KnownType::Void) {
                    return Err(fail(format!(
                        "instruction in block {} uses void result %{used} as a value",
                        block.id
                    )));
                }
            }
            match instruction {
                Instruction::Unary { operator, operand, .. } => {
                    if let Some(ty) = types.get(operand) {
                        let valid = match operator.as_str() {
                            "!" => *ty == KnownType::Boolean,
                            "+" | "-" => is_numeric_type(*ty),
                            _ => true,
                        };
                        if !valid {
                            return Err(fail(format!("unary operator '{operator}' cannot be applied to {ty:?} value in block {}", block.id)));
                        }
                    }
                }
                Instruction::Binary { operator, left, right, .. } => {
                    let left_type = types.get(left);
                    let right_type = types.get(right);
                    let numeric_operator = matches!(operator.as_str(), "-" | "*" | "/" | "%" | "<" | ">" | "<=" | ">=");
                    let logical_operator = matches!(operator.as_str(), "&&" | "||");

                    // Validate each known operand independently. A dynamic operand
                    // must not hide an invalid literal on the other side.
                    if operator == "+" {
                        let string_concatenation =
                            left_type == Some(&KnownType::String) || right_type == Some(&KnownType::String);
                        if !string_concatenation {
                            for (side, ty) in [("left", left_type), ("right", right_type)] {
                                if ty.is_some_and(|ty| !is_numeric_type(*ty)) {
                                    return Err(fail(format!("binary operator '+' requires numeric operands unless concatenating a String, found {ty:?} on {side} in block {}", block.id)));
                                }
                            }
                        }
                    } else if numeric_operator {
                        for (side, ty) in [("left", left_type), ("right", right_type)] {
                            if ty.is_some_and(|ty| !is_numeric_type(*ty)) {
                                return Err(fail(format!("binary operator '{operator}' requires a numeric {side} operand, found {ty:?} in block {}", block.id)));
                            }
                        }
                    } else if logical_operator {
                        for (side, ty) in [("left", left_type), ("right", right_type)] {
                            if ty.is_some_and(|ty| *ty != KnownType::Boolean) {
                                return Err(fail(format!("binary operator '{operator}' requires a Boolean {side} operand, found {ty:?} in block {}", block.id)));
                            }
                        }
                    } else if matches!(operator.as_str(), "==" | "!=") {
                        if let (Some(left_type), Some(right_type)) = (left_type, right_type) {
                            let compatible = left_type == right_type
                                || *left_type == KnownType::Null
                                || *right_type == KnownType::Null
                                || (is_numeric_type(*left_type) && is_numeric_type(*right_type));
                            if !compatible {
                                return Err(fail(format!("binary operator '{operator}' has incompatible known constant operands {left_type:?} and {right_type:?} in block {}", block.id)));
                            }
                        }
                    }
                }
                Instruction::SetIndex { target, index, value } => {
                    if let Some(ty) = types.get(index) {
                        if *ty != KnownType::Int {
                            return Err(fail(format!("array index in block {} has known type {ty:?}; expected Int", block.id)));
                        }
                    }
                    if let (Some(element_type), Some(value_type)) = (array_elements.get(target), types.get(value)) {
                        let compatible = element_type == value_type
                            || (is_numeric_type(*element_type) && is_numeric_type(*value_type))
                            || (*element_type == KnownType::String && *value_type == KnownType::Null);
                        if !compatible {
                            return Err(fail(format!("array assignment in block {} has known value type {value_type:?}, incompatible with element type {element_type:?}", block.id)));
                        }
                    }
                }
                Instruction::GetIndex { index, .. } => {
                    if let Some(ty) = types.get(index) {
                        if *ty != KnownType::Int {
                            return Err(fail(format!("array index in block {} has known type {ty:?}; expected Int", block.id)));
                        }
                    }
                }
                Instruction::MakeArray { elements, .. } => {
                    let known: Vec<KnownType> = elements.iter().filter_map(|value| types.get(value).copied()).collect();
                    if let Some(first) = known.first().copied() {
                        for current in known.iter().copied().skip(1) {
                            let compatible = (is_numeric_type(first) && is_numeric_type(current))
                                || first == current
                                || (first == KnownType::Null && current == KnownType::String)
                                || (current == KnownType::Null && first == KnownType::String);
                            if !compatible {
                                return Err(fail(format!("array in block {} contains incompatible known element types {first:?} and {current:?}", block.id)));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        if let Some(Terminator::Branch { condition, .. }) = &block.terminator {
            if let Some(ty) = types.get(condition) {
                if *ty != KnownType::Boolean {
                    return Err(fail(format!("branch condition in block {} has known type {ty:?}; expected Boolean", block.id)));
                }
            }
        }
    }
    Ok(())
}

fn known_type_matches_return_type(ty: KnownType, return_type: &str) -> Option<bool> {
    match return_type.trim() {
        "int" | "عدد" => Some(ty == KnownType::Int),
        "float" | "اعشاری" => Some(matches!(ty, KnownType::Int | KnownType::Float)),
        "double" | "دوریز" => Some(is_numeric_type(ty)),
        "string" | "رشته" => Some(matches!(ty, KnownType::String | KnownType::Null)),
        "char" | "نویسه" => Some(ty == KnownType::Character),
        "bool" | "درست‌نما" => Some(ty == KnownType::Boolean),
        "void" | "تهی" => Some(false),
        _ => if ty == KnownType::Null { Some(true) } else { None },
    }
}

fn verify_known_return_types(
    function: &IrFunction,
    types: &HashMap<ValueId, KnownType>,
) -> Result<(), IrVerificationError> {
    let fail = |message: String| IrVerificationError {
        function: function.name.clone(),
        message,
    };

    for block in &function.blocks {
        if let Some(Terminator::Return(Some(value))) = &block.terminator {
            if let Some(ty) = types.get(value).copied() {
                if known_type_matches_return_type(ty, &function.return_type) == Some(false) {
                    return Err(fail(format!(
                        "return value %{value} has known type {ty:?}, incompatible with return type '{}' in block {}",
                        function.return_type, block.id
                    )));
                }
            }
        }
    }
    Ok(())
}

fn verify_instruction_shapes(function: &IrFunction) -> Result<(), IrVerificationError> {
    let fail = |message: String| IrVerificationError { function: function.name.clone(), message };
    for block in &function.blocks {
        for instruction in &block.instructions {
            match instruction {
                Instruction::Load { name, .. } | Instruction::Store { name, .. } if name.is_empty() => {
                    return Err(fail(format!("local load/store has an empty name in block {}", block.id)));
                }
                Instruction::Unary { operator, .. } if !matches!(operator.as_str(), "!" | "+" | "-" | "~") => {
                    return Err(fail(format!("unsupported unary operator '{operator}' in block {}", block.id)));
                }
                Instruction::Binary { operator, .. }
                    if !matches!(operator.as_str(), "+" | "-" | "*" | "/" | "%" | "<" | ">" | "<=" | ">=" | "==" | "!=" | "&&" | "||" | "&" | "|" | "^" | "<<" | ">>") =>
                {
                    return Err(fail(format!("unsupported binary operator '{operator}' in block {}", block.id)));
                }
                Instruction::NewObject { ty, .. } if ty.is_empty() => {
                    return Err(fail(format!("object construction has an empty type name in block {}", block.id)));
                }
                Instruction::GetField { name, .. } | Instruction::SetField { name, .. } if name.is_empty() => {
                    return Err(fail(format!("field access has an empty field name in block {}", block.id)));
                }
                Instruction::Call { callee, .. } if callee.is_empty() => {
                    return Err(fail(format!("direct call has an empty callee name in block {}", block.id)));
                }
                _ => {}
            }
        }
    }
    Ok(())
}

fn verify_function(
    function: &IrFunction,
    signatures: &HashMap<String, Vec<(usize, Vec<String>, String)>>,
) -> Result<(), IrVerificationError> {
    let fail = |message: String| IrVerificationError {
        function: function.name.clone(),
        message,
    };

    if function.name.is_empty() {
        return Err(fail("function has an empty name".into()));
    }
    if function.return_type.is_empty() {
        return Err(fail("function has an empty return type".into()));
    }
    if function.parameters.iter().any(|parameter| parameter.is_empty()) {
        return Err(fail("function has an empty parameter name".into()));
    }
    if !function.parameter_types.is_empty() && function.parameter_types.len() != function.parameters.len() {
        return Err(fail("parameter type count does not match parameter count".into()));
    }
    if function.parameter_types.iter().any(|parameter_type| parameter_type.trim().is_empty()) {
        return Err(fail("function has an empty parameter type".into()));
    }

    let mut blocks = HashMap::<BlockId, &BasicBlock>::new();
    for block in &function.blocks {
        if blocks.insert(block.id, block).is_some() {
            return Err(fail(format!("duplicate basic-block id {}", block.id)));
        }
        if block.terminator.is_none() {
            return Err(fail(format!("basic block {} has no terminator", block.id)));
        }
    }
    if !blocks.contains_key(&function.entry) {
        return Err(fail(format!("entry block {} does not exist", function.entry)));
    }

    let mut predecessors = HashMap::<BlockId, Vec<BlockId>>::new();
    for block in &function.blocks {
        let terminator = block.terminator.as_ref().expect("terminators checked above");
        for target in successors(terminator) {
            if !blocks.contains_key(&target) {
                return Err(fail(format!("block {} branches to missing block {target}", block.id)));
            }
            predecessors.entry(target).or_default().push(block.id);
        }
    }

    let is_void = matches!(function.return_type.as_str(), "void" | "تهی");
    let mut parameter_names = HashSet::new();
    for parameter in &function.parameters {
        if !parameter_names.insert(parameter) {
            return Err(fail(format!("duplicate parameter name '{parameter}'")));
        }
    }
    for block in &function.blocks {
        if let Some(Terminator::Return(value)) = &block.terminator {
            if is_void && value.is_some() {
                return Err(fail(format!("void function returns a value in block {}", block.id)));
            }
            if !is_void && value.is_none() {
                return Err(fail(format!("non-void function returns without a value in block {}", block.id)));
            }
        }
    }

    verify_instruction_shapes(function)?;

    // Check types recoverable from constants, compatible local stores, and unique direct calls.
    let (known_types, known_array_elements) = known_value_types(function, signatures);
    verify_direct_call_arities(function, signatures, &known_types)?;
    verify_known_operand_types(function, &known_types, &known_array_elements)?;
    verify_known_return_types(function, &known_types)?;

    // Values are function-scoped. A definition must occur earlier in its block,
    // or in a block that dominates every reachable use.
    let mut definitions = HashMap::<ValueId, (BlockId, usize)>::new();
    for block in &function.blocks {
        for (index, instruction) in block.instructions.iter().enumerate() {
            if let Some(result) = instruction_result(instruction) {
                if definitions.insert(result, (block.id, index)).is_some() {
                    return Err(fail(format!("value %{result} is defined more than once")));
                }
            }
        }
    }

    let reachable = reachable_blocks(function.entry, &blocks);
    let dom = dominators(function.entry, &reachable, &predecessors);

    let check_use = |value: ValueId, use_block: BlockId, use_index: usize| -> Result<(), IrVerificationError> {
        let Some((definition_block, definition_index)) = definitions.get(&value).copied() else {
            return Err(fail(format!("block {use_block} uses undefined value %{value}")));
        };
        if definition_block == use_block {
            if definition_index >= use_index {
                return Err(fail(format!("block {use_block} uses value %{value} before its definition")));
            }
        } else if !dom.get(&use_block).is_some_and(|set| set.contains(&definition_block)) {
            return Err(fail(format!(
                "definition of value %{value} in block {definition_block} does not dominate its use in block {use_block}"
            )));
        }
        Ok(())
    };

    for block in &function.blocks {
        for (index, instruction) in block.instructions.iter().enumerate() {
            for used in instruction_uses(instruction) {
                check_use(used, block.id, index)?;
            }
        }
        let terminator = block.terminator.as_ref().expect("terminators checked above");
        for used in terminator_uses(terminator) {
            check_use(used, block.id, block.instructions.len())?;
        }
    }

    Ok(())
}

fn known_type_matches_parameter_type(ty: KnownType, parameter_type: &str) -> Option<bool> {
    match parameter_type.trim() {
        "int" | "عدد" => Some(ty == KnownType::Int),
        "float" | "اعشاری" => Some(matches!(ty, KnownType::Int | KnownType::Float)),
        "double" | "دوریز" => Some(is_numeric_type(ty)),
        "string" | "رشته" => Some(matches!(ty, KnownType::String | KnownType::Null)),
        "char" | "نویسه" => Some(ty == KnownType::Character),
        "bool" | "درست‌نما" => Some(ty == KnownType::Boolean),
        "void" | "تهی" => Some(false),
        _ => None,
    }
}

fn verify_direct_call_arities(
    function: &IrFunction,
    signatures: &HashMap<String, Vec<(usize, Vec<String>, String)>>,
    known_types: &HashMap<ValueId, KnownType>,
) -> Result<(), IrVerificationError> {
    let fail = |message: String| IrVerificationError { function: function.name.clone(), message };
    for block in &function.blocks {
        for instruction in &block.instructions {
            if let Instruction::Call { callee, receiver: None, arguments, .. } = instruction {
                if let Some(candidates) = signatures.get(callee) {
                    let arity_matches: Vec<_> = candidates.iter()
                        .filter(|(arity, _, _)| *arity == arguments.len())
                        .collect();
                    if arity_matches.is_empty() {
                        if candidates.len() == 1 {
                            return Err(fail(format!(
                                "direct call to '{callee}' has {} arguments; expected {} in block {}",
                                arguments.len(), candidates[0].0, block.id
                            )));
                        }
                        let expected = candidates.iter().map(|(arity, _, _)| *arity)
                            .collect::<HashSet<_>>();
                        let expected = expected.into_iter().collect::<Vec<_>>();
                        return Err(fail(format!(
                            "direct call to '{callee}' has {} arguments; available overload arities are {:?} in block {}",
                            arguments.len(), expected, block.id
                        )));
                    }

                    // Use every statically known argument to narrow overloads.
                    // Unknown argument types remain eligible; known incompatible
                    // arguments must never silently select an overload.
                    let matching: Vec<_> = arity_matches.iter().copied().filter(|(_, parameter_types, _)| {
                        arguments.iter().zip(parameter_types).all(|(argument, parameter_type)| {
                            known_types.get(argument).copied()
                                .and_then(|ty| known_type_matches_parameter_type(ty, parameter_type))
                                != Some(false)
                        })
                    }).collect();

                    if matching.is_empty() {
                        if arity_matches.len() == 1 {
                            let (_, parameter_types, _) = arity_matches[0];
                            for (index, (argument, parameter_type)) in arguments.iter().zip(parameter_types).enumerate() {
                                if let Some(argument_type) = known_types.get(argument).copied() {
                                    if known_type_matches_parameter_type(argument_type, parameter_type) == Some(false) {
                                        return Err(fail(format!(
                                            "argument {} of direct call to '{}' has known type {:?}, incompatible with parameter type '{}' in block {}",
                                            index + 1, callee, argument_type, parameter_type, block.id
                                        )));
                                    }
                                }
                            }
                        }
                        return Err(fail(format!(
                            "no overload of '{callee}' with {} arguments accepts the known argument types in block {}",
                            arguments.len(), block.id
                        )));
                    }
                } else if matches!(callee.as_str(), "Print" | "print" | "println" | "چاپ") {
                    continue;
                }
            }
        }
    }
    Ok(())
}

fn verify_unique_function_signatures(module: &IrModule) -> Result<(), IrVerificationError> {
    let mut signatures = HashSet::<(String, Vec<String>)>::new();
    for function in &module.functions {
        let parameter_types = if function.parameter_types.is_empty() {
            // Compatibility for hand-built legacy IR fixtures that predate
            // parameter type metadata. Arity is the strongest available key.
            vec![format!("#{}", function.parameters.len())]
        } else {
            function.parameter_types.iter().map(|name| canonical_ir_type(name)).collect()
        };
        let key = (function.name.clone(), parameter_types);
        if !signatures.insert(key) {
            return Err(IrVerificationError {
                function: function.name.clone(),
                message: "duplicate function signature in IR module".into(),
            });
        }
    }
    Ok(())
}

fn canonical_ir_type(name: &str) -> String {
    if let Some(element) = name.strip_suffix("[]") {
        return format!("{}[]", canonical_ir_type(element));
    }
    match name.trim() {
        "int" | "عدد" => "int".into(),
        "float" | "اعشاری" => "float".into(),
        "double" | "دوریز" => "double".into(),
        "string" | "رشته" => "string".into(),
        "char" | "نویسه" => "char".into(),
        "bool" | "درست‌نما" => "bool".into(),
        "void" | "تهی" => "void".into(),
        other => other.to_string(),
    }
}

pub fn verify(module: &IrModule) -> Result<(), IrVerificationError> {
    verify_unique_function_signatures(module)?;
    let mut signatures = HashMap::<String, Vec<(usize, Vec<String>, String)>>::new();
    for function in &module.functions {
        if !function.name.contains("::") {
            signatures.entry(function.name.clone()).or_default()
                .push((function.parameters.len(), function.parameter_types.clone(), function.return_type.clone()));
        }
    }
    for function in &module.functions {
        verify_function(function, &signatures)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{ir::{lower, BasicBlock, Constant, Instruction, IrFunction, IrModule, Terminator}, lexer::lex, parser::Parser};
    use super::verify;

    fn module_from_source(source: &str) -> IrModule {
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        lower(&program)
    }

    fn function(blocks: Vec<BasicBlock>) -> IrModule {
        IrModule {
            struct_types: Vec::new(), functions: vec![IrFunction {
                name: "test".into(),
                parameters: vec![],

                parameter_types: vec![],
                return_type: "void".into(),
                entry: 0,
                blocks,
            }],
        }
    }

    fn block(id: usize, instructions: Vec<Instruction>, terminator: Terminator) -> BasicBlock {
        BasicBlock { id, instructions, terminator: Some(terminator) }
    }

    #[test]
    fn rejects_duplicate_ir_function_signatures() {
        let module = IrModule { struct_types: Vec::new(), functions: vec![
            IrFunction {
                name: "sum".into(), parameters: vec!["a".into()], parameter_types: vec!["int".into()],
                return_type: "int".into(), entry: 0,
                blocks: vec![block(0, vec![Instruction::Constant { result: 0, value: Constant::Number("1".into()) }], Terminator::Return(Some(0)))],
            },
            IrFunction {
                name: "sum".into(), parameters: vec!["b".into()], parameter_types: vec!["عدد".into()],
                return_type: "int".into(), entry: 0,
                blocks: vec![block(0, vec![Instruction::Constant { result: 0, value: Constant::Number("2".into()) }], Terminator::Return(Some(0)))],
            },
        ]};
        assert!(verify(&module).unwrap_err().message.contains("duplicate function signature"));
    }

    #[test]
    fn accepts_distinct_ir_overload_signatures() {
        let module = IrModule { struct_types: Vec::new(), functions: vec![
            IrFunction {
                name: "select".into(), parameters: vec!["a".into()], parameter_types: vec!["int".into()],
                return_type: "int".into(), entry: 0,
                blocks: vec![block(0, vec![Instruction::Constant { result: 0, value: Constant::Number("1".into()) }], Terminator::Return(Some(0)))],
            },
            IrFunction {
                name: "select".into(), parameters: vec!["a".into()], parameter_types: vec!["string".into()],
                return_type: "int".into(), entry: 0,
                blocks: vec![block(0, vec![Instruction::Constant { result: 0, value: Constant::Number("2".into()) }], Terminator::Return(Some(0)))],
            },
        ]};
        assert!(verify(&module).is_ok());
    }

    #[test]
    fn rejects_parameter_type_count_mismatch() {
        let mut module = module_from_source("عدد جمع(عدد مقدار) { بازگردان مقدار؛ }");
        module.functions[0].parameter_types.clear();
        module.functions[0].parameter_types.push("int".into());
        module.functions[0].parameters.push("$extra".into());
        assert!(verify(&module).unwrap_err().message.contains("parameter type count"));
    }

    #[test]
    fn rejects_empty_parameter_types() {
        let mut module = module_from_source("عدد جمع(عدد مقدار) { بازگردان مقدار؛ }");
        module.functions[0].parameter_types[0].clear();
        assert!(verify(&module).unwrap_err().message.contains("empty parameter type"));
    }

    #[test]
    fn accepts_lowered_functions_and_control_flow() {
        let module = module_from_source(
            "عدد جمع(عدد الف، عدد ب) { اگر (درست) { بازگردان الف + ب؛ } وگرنه { بازگردان ۰؛ } }",
        );
        assert!(verify(&module).is_ok());
    }

    #[test]
    fn rejects_value_return_from_void_function() {
        let mut module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("1".into()) },
        ], Terminator::Return(Some(0)))]);
        assert!(verify(&module).unwrap_err().message.contains("void function returns a value"));
        module.functions[0].return_type = "تهی".into();
        assert!(verify(&module).unwrap_err().message.contains("void function returns a value"));
    }

    #[test]
    fn rejects_wrong_arity_for_unique_direct_function_call() {
        let module = IrModule { struct_types: Vec::new(), functions: vec![
            IrFunction {
                name: "target".into(),
                parameters: vec!["value".into()],

                parameter_types: vec![],
                return_type: "int".into(),
                entry: 0,
                blocks: vec![block(0, vec![
                    Instruction::Constant { result: 0, value: Constant::Number("1".into()) },
                ], Terminator::Return(Some(0)))],
            },
            IrFunction {
                name: "caller".into(),
                parameters: vec![],

                parameter_types: vec![],
                return_type: "void".into(),
                entry: 0,
                blocks: vec![block(0, vec![
                    Instruction::Call { result: 0, callee: "target".into(), receiver: None, arguments: vec![] },
                ], Terminator::Return(None))],
            },
        ]};
        assert!(verify(&module).unwrap_err().message.contains("expected 1"));
    }

    #[test]
    fn user_defined_print_function_overrides_builtin_call_fallback() {
        let module = IrModule { struct_types: Vec::new(), functions: vec![
            IrFunction {
                name: "Print".into(),
                parameters: vec!["value".into()],

                parameter_types: vec![],
                return_type: "int".into(),
                entry: 0,
                blocks: vec![block(0, vec![
                    Instruction::Constant { result: 0, value: Constant::Number("1".into()) },
                ], Terminator::Return(Some(0)))],
            },
            IrFunction {
                name: "caller".into(),
                parameters: vec![],

                parameter_types: vec![],
                return_type: "void".into(),
                entry: 0,
                blocks: vec![block(0, vec![
                    Instruction::Call { result: 0, callee: "Print".into(), receiver: None, arguments: vec![] },
                ], Terminator::Return(None))],
            },
        ]};
        assert!(verify(&module).unwrap_err().message.contains("expected 1"));
    }

    #[test]
    fn resolves_same_arity_overloads_using_known_argument_types() {
        let module = module_from_source(
            "عدد گزینش(عدد مقدار) { بازگردان مقدار؛ } عدد گزینش(رشته مقدار) { بازگردان ۱؛ } تهی آغاز() { گزینش(۱)؛ }",
        );
        assert!(verify(&module).is_ok());
    }

    #[test]
    fn rejects_same_arity_overloads_when_all_known_argument_types_are_incompatible() {
        let module = module_from_source(
            "عدد گزینش(عدد مقدار) { بازگردان مقدار؛ } عدد گزینش(رشته مقدار) { بازگردان ۱؛ } تهی آغاز() { گزینش(درست)؛ }",
        );
        assert!(verify(&module).unwrap_err().message.contains("no overload"));
    }

    #[test]
    fn rejects_void_function_result_used_as_an_operand() {
        let module = IrModule { struct_types: Vec::new(), functions: vec![
            IrFunction {
                name: "do_work".into(),
                parameters: vec![],

                parameter_types: vec![],
                return_type: "void".into(),
                entry: 0,
                blocks: vec![block(0, vec![], Terminator::Return(None))],
            },
            IrFunction {
                name: "caller".into(),
                parameters: vec![],

                parameter_types: vec![],
                return_type: "void".into(),
                entry: 0,
                blocks: vec![block(0, vec![
                    Instruction::Call { result: 0, callee: "do_work".into(), receiver: None, arguments: vec![] },
                    Instruction::Constant { result: 1, value: Constant::Number("1".into()) },
                    Instruction::Binary { result: 2, operator: "+".into(), left: 0, right: 1 },
                ], Terminator::Return(None))],
            },
        ]};
        assert!(verify(&module).unwrap_err().message.contains("uses void result"));
    }

    #[test]
    fn verifies_known_return_type_of_unique_direct_function_call() {
        let module = IrModule { struct_types: Vec::new(), functions: vec![
            IrFunction {
                name: "text_value".into(),
                parameters: vec![],

                parameter_types: vec![],
                return_type: "string".into(),
                entry: 0,
                blocks: vec![block(0, vec![
                    Instruction::Constant { result: 0, value: Constant::String("text".into()) },
                ], Terminator::Return(Some(0)))],
            },
            IrFunction {
                name: "caller".into(),
                parameters: vec![],

                parameter_types: vec![],
                return_type: "int".into(),
                entry: 0,
                blocks: vec![block(0, vec![
                    Instruction::Call { result: 0, callee: "text_value".into(), receiver: None, arguments: vec![] },
                ], Terminator::Return(Some(0)))],
            },
        ]};
        assert!(verify(&module).unwrap_err().message.contains("known type String"));
    }

    #[test]
    fn rejects_local_constant_return_with_incompatible_type() {
        let mut module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::String("wrong".into()) },
            Instruction::Store { name: "message".into(), value: 0 },
            Instruction::Load { result: 1, name: "message".into() },
        ], Terminator::Return(Some(1)))]);
        module.functions[0].return_type = "int".into();
        assert!(verify(&module).unwrap_err().message.contains("known type String"));
    }

    #[test]
    fn accepts_local_numeric_return_widening() {
        let mut module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("12".into()) },
            Instruction::Store { name: "amount".into(), value: 0 },
            Instruction::Load { result: 1, name: "amount".into() },
        ], Terminator::Return(Some(1)))]);
        module.functions[0].return_type = "double".into();
        assert!(verify(&module).is_ok());
    }

    #[test]
    fn checks_known_local_types_in_binary_operations() {
        let module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::String("text".into()) },
            Instruction::Store { name: "value".into(), value: 0 },
            Instruction::Load { result: 1, name: "value".into() },
            Instruction::Constant { result: 2, value: Constant::Number("2".into()) },
            Instruction::Binary { result: 3, operator: "*".into(), left: 1, right: 2 },
        ], Terminator::Return(None))]);
        assert!(verify(&module).unwrap_err().message.contains("numeric left operand"));
    }

    #[test]
    fn rejects_constant_return_with_incompatible_primitive_type() {
        let mut module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::String("wrong".into()) },
        ], Terminator::Return(Some(0)))]);
        module.functions[0].return_type = "int".into();
        assert!(verify(&module).unwrap_err().message.contains("incompatible with return type"));

        let mut boolean = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("1".into()) },
        ], Terminator::Return(Some(0)))]);
        boolean.functions[0].return_type = "bool".into();
        assert!(verify(&boolean).unwrap_err().message.contains("incompatible with return type"));
    }

    #[test]
    fn accepts_compatible_constant_returns_and_numeric_widening() {
        let mut integer = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("1".into()) },
        ], Terminator::Return(Some(0)))]);
        integer.functions[0].return_type = "int".into();
        assert!(verify(&integer).is_ok());

        let mut widened = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("1".into()) },
        ], Terminator::Return(Some(0)))]);
        widened.functions[0].return_type = "double".into();
        assert!(verify(&widened).is_ok());

        let mut text = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::String("رافوک".into()) },
        ], Terminator::Return(Some(0)))]);
        text.functions[0].return_type = "رشته".into();
        assert!(verify(&text).is_ok());
    }

    #[test]
    fn rejects_incompatible_return_type_from_binary_expression() {
        let mut module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::String("text".into()) },
            Instruction::Constant { result: 1, value: Constant::Number("2".into()) },
            Instruction::Binary { result: 2, operator: "+".into(), left: 0, right: 1 },
        ], Terminator::Return(Some(2)))]);
        module.functions[0].return_type = "int".into();
        assert!(verify(&module).unwrap_err().message.contains("incompatible with return type"));
    }

    #[test]
    fn infers_indexed_array_element_type_for_return_verification() {
        let mut module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("7".into()) },
            Instruction::MakeArray { result: 1, elements: vec![0] },
            Instruction::Constant { result: 2, value: Constant::Number("0".into()) },
            Instruction::GetIndex { result: 3, target: 1, index: 2 },
        ], Terminator::Return(Some(3))) ]);
        module.functions[0].return_type = "string".into();
        assert!(verify(&module).unwrap_err().message.contains("known type Int"));
    }

    #[test]
    fn infers_array_element_type_from_binary_expression_values() {
        let mut module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("3".into()) },
            Instruction::Constant { result: 1, value: Constant::Number("4".into()) },
            Instruction::Binary { result: 2, operator: "+".into(), left: 0, right: 1 },
            Instruction::MakeArray { result: 3, elements: vec![2] },
            Instruction::Constant { result: 4, value: Constant::Number("0".into()) },
            Instruction::GetIndex { result: 5, target: 3, index: 4 },
        ], Terminator::Return(Some(5)))]);
        module.functions[0].return_type = "string".into();
        assert!(verify(&module).unwrap_err().message.contains("known type Int"));
    }

    #[test]
    fn infers_array_element_type_through_local_store_and_load() {
        let mut module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("7".into()) },
            Instruction::MakeArray { result: 1, elements: vec![0] },
            Instruction::Store { name: "items".into(), value: 1 },
            Instruction::Load { result: 2, name: "items".into() },
            Instruction::Constant { result: 3, value: Constant::Number("0".into()) },
            Instruction::GetIndex { result: 4, target: 2, index: 3 },
        ], Terminator::Return(Some(4)))]);
        module.functions[0].return_type = "string".into();
        assert!(verify(&module).unwrap_err().message.contains("known type Int"));
    }

    #[test]
    fn infers_array_element_type_from_local_scalar_loads() {
        let mut module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("7".into()) },
            Instruction::Store { name: "item".into(), value: 0 },
            Instruction::Load { result: 1, name: "item".into() },
            Instruction::MakeArray { result: 2, elements: vec![1] },
            Instruction::Constant { result: 3, value: Constant::Number("0".into()) },
            Instruction::GetIndex { result: 4, target: 2, index: 3 },
        ], Terminator::Return(Some(4)))]);
        module.functions[0].return_type = "string".into();
        assert!(verify(&module).unwrap_err().message.contains("known type Int"));
    }

    #[test]
    fn checks_indexed_assignment_through_local_array_load() {
        let module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("7".into()) },
            Instruction::MakeArray { result: 1, elements: vec![0] },
            Instruction::Store { name: "items".into(), value: 1 },
            Instruction::Load { result: 2, name: "items".into() },
            Instruction::Constant { result: 3, value: Constant::Number("0".into()) },
            Instruction::Constant { result: 4, value: Constant::String("wrong".into()) },
            Instruction::SetIndex { target: 2, index: 3, value: 4 },
        ], Terminator::Return(None))]);
        assert!(verify(&module).unwrap_err().message.contains("incompatible with element type"));
    }

    #[test]
    fn rejects_incompatible_value_assigned_to_known_array_element_type() {
        let module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("7".into()) },
            Instruction::MakeArray { result: 1, elements: vec![0] },
            Instruction::Constant { result: 2, value: Constant::Number("0".into()) },
            Instruction::Constant { result: 3, value: Constant::String("wrong".into()) },
            Instruction::SetIndex { target: 1, index: 2, value: 3 },
        ], Terminator::Return(None))]);
        assert!(verify(&module).unwrap_err().message.contains("incompatible with element type"));
    }

    #[test]
    fn rejects_empty_return_from_non_void_function() {
        let mut module = function(vec![block(0, vec![], Terminator::Return(None))]);
        module.functions[0].return_type = "int".into();
        assert!(verify(&module).unwrap_err().message.contains("non-void function returns without a value"));
    }

    #[test]
    fn rejects_empty_ir_function_metadata() {
        let mut module = function(vec![block(0, vec![], Terminator::Return(None))]);
        module.functions[0].name.clear();
        assert!(verify(&module).unwrap_err().message.contains("empty name"));

        module.functions[0].name = "test".into();
        module.functions[0].return_type.clear();
        assert!(verify(&module).unwrap_err().message.contains("empty return type"));

        module.functions[0].return_type = "void".into();
        module.functions[0].parameters = vec![String::new()];
        assert!(verify(&module).unwrap_err().message.contains("empty parameter name"));
    }

    #[test]
    fn rejects_duplicate_ir_parameter_names() {
        let mut module = function(vec![block(0, vec![], Terminator::Return(None))]);
        module.functions[0].parameters = vec!["value".into(), "value".into()];
        assert!(verify(&module).unwrap_err().message.contains("duplicate parameter"));
    }

    #[test]
    fn rejects_unknown_ir_unary_operator() {
        let module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("1".into()) },
            Instruction::Unary { result: 1, operator: "++".into(), operand: 0 },
        ], Terminator::Return(None))]);
        assert!(verify(&module).unwrap_err().message.contains("unsupported unary operator"));
    }

    #[test]
    fn rejects_unknown_ir_binary_operator() {
        let module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("1".into()) },
            Instruction::Constant { result: 1, value: Constant::Number("2".into()) },
            Instruction::Binary { result: 2, operator: "**".into(), left: 0, right: 1 },
        ], Terminator::Return(None))]);
        assert!(verify(&module).unwrap_err().message.contains("unsupported binary operator"));
    }

    #[test]
    fn rejects_empty_ir_symbol_names() {
        let module = function(vec![block(0, vec![
            Instruction::Load { result: 0, name: String::new() },
        ], Terminator::Return(None))]);
        assert!(verify(&module).unwrap_err().message.contains("empty name"));
    }

    #[test]
    fn rejects_non_boolean_constant_branch_condition() {
        let module = function(vec![
            block(0, vec![Instruction::Constant { result: 0, value: Constant::Number("1".into()) }],
                Terminator::Branch { condition: 0, then_block: 1, else_block: 1 }),
            block(1, vec![], Terminator::Return(None)),
        ]);
        assert!(verify(&module).unwrap_err().message.contains("expected Boolean"));
    }

    #[test]
    fn recognizes_persian_decimal_separator_when_checking_indices() {
        let module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("۱۲٫۵".into()) },
            Instruction::Constant { result: 1, value: Constant::Number("۷".into()) },
            Instruction::MakeArray { result: 2, elements: vec![1] },
            Instruction::GetIndex { result: 3, target: 2, index: 0 },
        ], Terminator::Return(None))]);
        assert!(verify(&module).unwrap_err().message.contains("expected Int"));
    }

    #[test]
    fn accepts_persian_integer_array_indices() {
        let module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("۲".into()) },
            Instruction::Constant { result: 1, value: Constant::Number("۷".into()) },
            Instruction::MakeArray { result: 2, elements: vec![1] },
            Instruction::GetIndex { result: 3, target: 2, index: 0 },
        ], Terminator::Return(None))]);
        assert!(verify(&module).is_ok());
    }

    #[test]
    fn rejects_double_constant_returned_as_float() {
        let mut module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("1d".into()) },
        ], Terminator::Return(Some(0)))]);
        module.functions[0].return_type = "float".into();
        assert!(verify(&module).unwrap_err().message.contains("incompatible with return type"));
    }

    #[test]
    fn rejects_non_integer_constant_array_indices() {
        let module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("1.5".into()) },
            Instruction::Constant { result: 1, value: Constant::Number("10".into()) },
            Instruction::MakeArray { result: 2, elements: vec![1] },
            Instruction::GetIndex { result: 3, target: 2, index: 0 },
        ], Terminator::Return(None))]);
        assert!(verify(&module).unwrap_err().message.contains("expected Int"));
    }

    #[test]
    fn rejects_incompatible_known_array_element_types() {
        let module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("1".into()) },
            Instruction::Constant { result: 1, value: Constant::String("text".into()) },
            Instruction::MakeArray { result: 2, elements: vec![0, 1] },
        ], Terminator::Return(None))]);
        assert!(verify(&module).unwrap_err().message.contains("incompatible known element types"));
    }

    #[test]
    fn accepts_numeric_widening_in_known_array_elements() {
        let module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("1".into()) },
            Instruction::Constant { result: 1, value: Constant::Number("2.5".into()) },
            Instruction::MakeArray { result: 2, elements: vec![0, 1] },
        ], Terminator::Return(None))]);
        assert!(verify(&module).is_ok());
    }

    #[test]
    fn recognizes_based_integer_constants_as_signed_integers() {
        let mut module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("0xFF".into()) },
            Instruction::Unary { result: 1, operator: "~".into(), operand: 0 },
        ], Terminator::Return(Some(1)))]);
        module.functions[0].return_type = "int".into();
        assert!(verify(&module).is_ok());
    }

    #[test]
    fn accepts_equality_between_numeric_types() {
        let module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("1".into()) },
            Instruction::Constant { result: 1, value: Constant::Number("1.0".into()) },
            Instruction::Binary { result: 2, operator: "==".into(), left: 0, right: 1 },
        ], Terminator::Return(None))]);
        assert!(verify(&module).is_ok());
    }

    #[test]
    fn accepts_known_string_concatenation() {
        let module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::String("hello".into()) },
            Instruction::Constant { result: 1, value: Constant::String(" world".into()) },
            Instruction::Binary { result: 2, operator: "+".into(), left: 0, right: 1 },
        ], Terminator::Return(None))]);
        assert!(verify(&module).is_ok());
    }

    #[test]
    fn accepts_mixed_known_string_and_numeric_addition() {
        let module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::String("hello".into()) },
            Instruction::Constant { result: 1, value: Constant::Number("2".into()) },
            Instruction::Binary { result: 2, operator: "+".into(), left: 0, right: 1 },
        ], Terminator::Return(None))]);
        assert!(verify(&module).is_ok());
    }

    #[test]
    fn rejects_non_numeric_addition_without_string_concatenation() {
        let module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Boolean(true) },
            Instruction::Constant { result: 1, value: Constant::Number("2".into()) },
            Instruction::Binary { result: 2, operator: "+".into(), left: 0, right: 1 },
        ], Terminator::Return(None))]);
        assert!(verify(&module).unwrap_err().message.contains("requires numeric operands"));
    }

    #[test]
    fn rejects_known_invalid_operand_when_other_operand_is_dynamic() {
        let module = function(vec![block(0, vec![
            Instruction::Load { result: 0, name: "dynamic".into() },
            Instruction::Constant { result: 1, value: Constant::String("wrong".into()) },
            Instruction::Binary { result: 2, operator: "*".into(), left: 0, right: 1 },
        ], Terminator::Return(None))]);
        assert!(verify(&module).unwrap_err().message.contains("numeric right operand"));
    }

    #[test]
    fn rejects_known_non_boolean_logical_operand_when_other_is_dynamic() {
        let module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Boolean(true) },
            Instruction::Load { result: 1, name: "dynamic".into() },
            Instruction::Binary { result: 2, operator: "&&".into(), left: 0, right: 1 },
        ], Terminator::Return(None))]);
        // The dynamic operand remains unknown here, but the known Boolean is valid.
        assert!(verify(&module).is_ok());

        let invalid = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("1".into()) },
            Instruction::Load { result: 1, name: "dynamic".into() },
            Instruction::Binary { result: 2, operator: "&&".into(), left: 0, right: 1 },
        ], Terminator::Return(None))]);
        assert!(verify(&invalid).unwrap_err().message.contains("Boolean left operand"));
    }

    #[test]
    fn accepts_boolean_branch_and_numeric_arithmetic() {
        let module = function(vec![
            block(0, vec![
                Instruction::Constant { result: 0, value: Constant::Number("2".into()) },
                Instruction::Constant { result: 1, value: Constant::Number("3".into()) },
                Instruction::Binary { result: 2, operator: "+".into(), left: 0, right: 1 },
                Instruction::Constant { result: 3, value: Constant::Boolean(true) },
            ], Terminator::Branch { condition: 3, then_block: 1, else_block: 1 }),
            block(1, vec![], Terminator::Return(None)),
        ]);
        assert!(verify(&module).is_ok());
    }

    #[test]
    fn rejects_missing_entry_block() {
        let module = function(vec![block(1, vec![], Terminator::Return(None))]);
        assert!(verify(&module).unwrap_err().message.contains("entry block"));
    }

    #[test]
    fn rejects_missing_branch_target() {
        let module = function(vec![block(0, vec![], Terminator::Jump(9))]);
        assert!(verify(&module).unwrap_err().message.contains("missing block"));
    }

    #[test]
    fn rejects_undefined_value_uses() {
        let module = function(vec![block(0, vec![Instruction::Store { name: "x".into(), value: 42 }], Terminator::Return(None))]);
        assert!(verify(&module).unwrap_err().message.contains("undefined value"));
    }

    #[test]
    fn rejects_duplicate_value_definitions() {
        let module = function(vec![block(0, vec![
            Instruction::LoadThis { result: 3 },
            Instruction::LoadThis { result: 3 },
        ], Terminator::Return(None))]);
        assert!(verify(&module).unwrap_err().message.contains("defined more than once"));
    }

    #[test]
    fn rejects_unterminated_blocks() {
        let module = function(vec![BasicBlock { id: 0, instructions: vec![], terminator: None }]);
        assert!(verify(&module).unwrap_err().message.contains("no terminator"));
    }

    #[test]
    fn rejects_use_before_definition_in_same_block() {
        let module = function(vec![block(0, vec![
            Instruction::Store { name: "x".into(), value: 1 },
            Instruction::Constant { result: 1, value: Constant::Number("1".into()) },
        ], Terminator::Return(None))]);
        assert!(verify(&module).unwrap_err().message.contains("before its definition"));
    }

    #[test]
    fn rejects_value_from_non_dominating_branch() {
        let module = function(vec![
            block(0, vec![
                Instruction::Constant { result: 0, value: Constant::Boolean(true) },
            ], Terminator::Branch { condition: 0, then_block: 1, else_block: 2 }),
            block(1, vec![
                Instruction::Constant { result: 1, value: Constant::Number("7".into()) },
            ], Terminator::Jump(3)),
            block(2, vec![], Terminator::Jump(3)),
            block(3, vec![
                Instruction::Store { name: "result".into(), value: 1 },
            ], Terminator::Return(None)),
        ]);
        assert!(verify(&module).unwrap_err().message.contains("does not dominate"));
    }

    #[test]
    fn ignores_unreachable_predecessors_when_computing_dominators() {
        let module = function(vec![
            block(0, vec![
                Instruction::Constant { result: 0, value: Constant::Number("7".into()) },
            ], Terminator::Jump(1)),
            block(1, vec![
                Instruction::Store { name: "result".into(), value: 0 },
            ], Terminator::Return(None)),
            // This block is structurally valid but cannot be reached from entry.
            block(2, vec![], Terminator::Jump(1)),
        ]);
        assert!(verify(&module).is_ok());
    }

    #[test]
    fn accepts_value_defined_in_dominating_block() {
        let module = function(vec![
            block(0, vec![
                Instruction::Constant { result: 0, value: Constant::Number("7".into()) },
            ], Terminator::Jump(1)),
            block(1, vec![
                Instruction::Store { name: "result".into(), value: 0 },
            ], Terminator::Return(None)),
        ]);
        assert!(verify(&module).is_ok());
    }

    #[test]
    fn rejects_known_argument_type_incompatible_with_direct_call_parameter() {
        let module = IrModule { struct_types: Vec::new(), functions: vec![
            IrFunction {
                name: "target".into(),
                parameters: vec!["text".into()],
                parameter_types: vec!["string".into()],
                return_type: "void".into(),
                entry: 0,
                blocks: vec![block(0, vec![], Terminator::Return(None))],
            },
            IrFunction {
                name: "caller".into(),
                parameters: vec![],
                parameter_types: vec![],
                return_type: "void".into(),
                entry: 0,
                blocks: vec![block(0, vec![
                    Instruction::Constant { result: 0, value: Constant::Number("42".into()) },
                    Instruction::Call { result: 1, callee: "target".into(), receiver: None, arguments: vec![0] },
                ], Terminator::Return(None))],
            },
        ]};
        assert!(verify(&module).unwrap_err().message.contains("incompatible with parameter type 'string'"));
    }

    #[test]
    fn accepts_numeric_widening_for_known_direct_call_arguments() {
        let module = IrModule { struct_types: Vec::new(), functions: vec![
            IrFunction {
                name: "target".into(),
                parameters: vec!["value".into()],
                parameter_types: vec!["double".into()],
                return_type: "void".into(),
                entry: 0,
                blocks: vec![block(0, vec![], Terminator::Return(None))],
            },
            IrFunction {
                name: "caller".into(),
                parameters: vec![],
                parameter_types: vec![],
                return_type: "void".into(),
                entry: 0,
                blocks: vec![block(0, vec![
                    Instruction::Constant { result: 0, value: Constant::Number("42".into()) },
                    Instruction::Call { result: 1, callee: "target".into(), receiver: None, arguments: vec![0] },
                ], Terminator::Return(None))],
            },
        ]};
        assert!(verify(&module).is_ok());
    } 
    #[test]
    fn propagates_indexed_read_types_through_nested_array_literals() {
        let mut module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("3".into()) },
            Instruction::Constant { result: 1, value: Constant::Number("4".into()) },
            Instruction::Binary { result: 2, operator: "+".into(), left: 0, right: 1 },
            Instruction::MakeArray { result: 3, elements: vec![2] },
            Instruction::Constant { result: 4, value: Constant::Number("0".into()) },
            Instruction::GetIndex { result: 5, target: 3, index: 4 },
            Instruction::MakeArray { result: 6, elements: vec![5] },
            Instruction::GetIndex { result: 7, target: 6, index: 4 },
        ], Terminator::Return(Some(7)))]);
        module.functions[0].return_type = "string".into();
        assert!(verify(&module).unwrap_err().message.contains("known type Int"));
    }

    #[test]
    fn infers_overloaded_call_result_from_known_argument_types() {
        let module = IrModule { struct_types: Vec::new(), functions: vec![
            IrFunction {
                name: "choose".into(),
                parameters: vec!["value".into()],
                parameter_types: vec!["int".into()],
                return_type: "int".into(),
                entry: 0,
                blocks: vec![block(0, vec![
                    Instruction::Constant { result: 0, value: Constant::Number("1".into()) },
                ], Terminator::Return(Some(0)))],
            },
            IrFunction {
                name: "choose".into(),
                parameters: vec!["value".into()],
                parameter_types: vec!["string".into()],
                return_type: "string".into(),
                entry: 0,
                blocks: vec![block(0, vec![
                    Instruction::Constant { result: 0, value: Constant::String("ok".into()) },
                ], Terminator::Return(Some(0)))],
            },
            IrFunction {
                name: "caller".into(),
                parameters: vec![],
                parameter_types: vec![],
                return_type: "string".into(),
                entry: 0,
                blocks: vec![block(0, vec![
                    Instruction::Constant { result: 0, value: Constant::String("input".into()) },
                    Instruction::Call { result: 1, callee: "choose".into(), receiver: None, arguments: vec![0] },
                ], Terminator::Return(Some(1)))],
            },
        ]};
        assert!(verify(&module).is_ok());
    }

    #[test]
    fn rejects_return_type_incompatible_with_selected_overload_result() {
        let module = IrModule { struct_types: Vec::new(), functions: vec![
            IrFunction {
                name: "choose".into(),
                parameters: vec!["value".into()],
                parameter_types: vec!["string".into()],
                return_type: "string".into(),
                entry: 0,
                blocks: vec![block(0, vec![
                    Instruction::Constant { result: 0, value: Constant::String("ok".into()) },
                ], Terminator::Return(Some(0)))],
            },
            IrFunction {
                name: "caller".into(),
                parameters: vec![],
                parameter_types: vec![],
                return_type: "int".into(),
                entry: 0,
                blocks: vec![block(0, vec![
                    Instruction::Constant { result: 0, value: Constant::String("input".into()) },
                    Instruction::Call { result: 1, callee: "choose".into(), receiver: None, arguments: vec![0] },
                ], Terminator::Return(Some(1)))],
            },
        ]};
        assert!(verify(&module).unwrap_err().message.contains("known type String"));
    }

    #[test]
    fn propagates_expression_types_into_local_loads_after_expression_inference() {
        let mut module = function(vec![block(0, vec![
            Instruction::Constant { result: 0, value: Constant::Number("3".into()) },
            Instruction::Constant { result: 1, value: Constant::Number("4".into()) },
            Instruction::Binary { result: 2, operator: "+".into(), left: 0, right: 1 },
            Instruction::Store { name: "computed".into(), value: 2 },
            Instruction::Load { result: 3, name: "computed".into() },
        ], Terminator::Return(Some(3)))]);
        module.functions[0].return_type = "string".into();
        assert!(verify(&module).unwrap_err().message.contains("known type Int"));
    }

}
