use std::collections::{HashMap, HashSet};

use crate::ir::{BasicBlock, Instruction, IrFunction, IrModule, Terminator};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrVerificationError {
    pub function: String,
    pub message: String,
}

fn instruction_result(instruction: &Instruction) -> Option<usize> {
    match instruction {
        Instruction::Constant { result, .. }
        | Instruction::Load { result, .. }
        | Instruction::LoadThis { result }
        | Instruction::Unary { result, .. }
        | Instruction::Binary { result, .. }
        | Instruction::NewObject { result, .. }
        | Instruction::GetField { result, .. }
        | Instruction::Call { result, .. }
        | Instruction::CallIndirect { result, .. }
        | Instruction::MakeArray { result, .. }
        | Instruction::GetIndex { result, .. } => Some(*result),
        Instruction::Store { .. } | Instruction::SetField { .. } | Instruction::SetIndex { .. } => None,
    }
}

fn instruction_uses(instruction: &Instruction) -> Vec<usize> {
    match instruction {
        Instruction::Constant { .. } | Instruction::Load { .. } | Instruction::LoadThis { .. } => vec![],
        Instruction::Store { value, .. } => vec![*value],
        Instruction::Unary { operand, .. } => vec![*operand],
        Instruction::Binary { left, right, .. } => vec![*left, *right],
        Instruction::NewObject { arguments, .. } | Instruction::MakeArray { elements: arguments, .. } => arguments.clone(),
        Instruction::GetField { object, .. } => vec![*object],
        Instruction::SetField { object, value, .. } => vec![*object, *value],
        Instruction::Call { receiver, arguments, .. } => {
            receiver.iter().copied().chain(arguments.iter().copied()).collect()
        }
        Instruction::CallIndirect { callee, arguments, .. } => {
            std::iter::once(*callee).chain(arguments.iter().copied()).collect()
        }
        Instruction::GetIndex { target, index, .. } => vec![*target, *index],
        Instruction::SetIndex { target, index, value } => vec![*target, *index, *value],
    }
}

fn terminator_uses(terminator: &Terminator) -> Vec<usize> {
    match terminator {
        Terminator::Return(value) => value.iter().copied().collect(),
        Terminator::Branch { condition, .. } => vec![*condition],
        Terminator::Jump(_) | Terminator::Unreachable => vec![],
    }
}

fn verify_function(function: &IrFunction) -> Result<(), IrVerificationError> {
    let fail = |message: String| IrVerificationError {
        function: function.name.clone(),
        message,
    };

    let mut blocks = HashMap::<usize, &BasicBlock>::new();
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

    let mut definitions = HashSet::new();
    for block in &function.blocks {
        for instruction in &block.instructions {
            if let Some(result) = instruction_result(instruction) {
                if !definitions.insert(result) {
                    return Err(fail(format!("value %{result} is defined more than once")));
                }
            }
        }
    }

    for block in &function.blocks {
        for instruction in &block.instructions {
            for used in instruction_uses(instruction) {
                if !definitions.contains(&used) {
                    return Err(fail(format!("block {} uses undefined value %{used}", block.id)));
                }
            }
        }

        let terminator = block.terminator.as_ref().expect("terminators checked above");
        for used in terminator_uses(terminator) {
            if !definitions.contains(&used) {
                return Err(fail(format!("block {} terminator uses undefined value %{used}", block.id)));
            }
        }

        let targets: Vec<usize> = match terminator {
            Terminator::Jump(target) => vec![*target],
            Terminator::Branch { then_block, else_block, .. } => vec![*then_block, *else_block],
            Terminator::Return(_) | Terminator::Unreachable => vec![],
        };
        for target in targets {
            if !blocks.contains_key(&target) {
                return Err(fail(format!("block {} branches to missing block {target}", block.id)));
            }
        }
    }

    Ok(())
}

pub fn verify(module: &IrModule) -> Result<(), IrVerificationError> {
    for function in &module.functions {
        verify_function(function)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{ir::{lower, BasicBlock, Instruction, IrFunction, IrModule, Terminator}, lexer::lex, parser::Parser};
    use super::verify;

    fn module_from_source(source: &str) -> IrModule {
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        lower(&program)
    }

    fn function(blocks: Vec<BasicBlock>) -> IrModule {
        IrModule {
            functions: vec![IrFunction {
                name: "test".into(),
                parameters: vec![],
                return_type: "void".into(),
                entry: 0,
                blocks,
            }],
        }
    }

    #[test]
    fn accepts_lowered_functions_and_control_flow() {
        let module = module_from_source(
            "عدد جمع(عدد الف، عدد ب) { اگر (درست) { بازگردان الف + ب؛ } وگرنه { بازگردان ۰؛ } }",
        );
        assert!(verify(&module).is_ok());
    }

    #[test]
    fn rejects_missing_entry_block() {
        let module = function(vec![BasicBlock {
            id: 1,
            instructions: vec![],
            terminator: Some(Terminator::Return(None)),
        }]);
        assert!(verify(&module).unwrap_err().message.contains("entry block"));
    }

    #[test]
    fn rejects_missing_branch_target() {
        let module = function(vec![BasicBlock {
            id: 0,
            instructions: vec![],
            terminator: Some(Terminator::Jump(9)),
        }]);
        assert!(verify(&module).unwrap_err().message.contains("missing block"));
    }

    #[test]
    fn rejects_undefined_value_uses() {
        let module = function(vec![BasicBlock {
            id: 0,
            instructions: vec![Instruction::Store { name: "x".into(), value: 42 }],
            terminator: Some(Terminator::Return(None)),
        }]);
        assert!(verify(&module).unwrap_err().message.contains("undefined value"));
    }

    #[test]
    fn rejects_duplicate_value_definitions() {
        let module = function(vec![BasicBlock {
            id: 0,
            instructions: vec![
                Instruction::LoadThis { result: 3 },
                Instruction::LoadThis { result: 3 },
            ],
            terminator: Some(Terminator::Return(None)),
        }]);
        assert!(verify(&module).unwrap_err().message.contains("defined more than once"));
    }

    #[test]
    fn rejects_unterminated_blocks() {
        let module = function(vec![BasicBlock {
            id: 0,
            instructions: vec![],
            terminator: None,
        }]);
        assert!(verify(&module).unwrap_err().message.contains("no terminator"));
    }
}
