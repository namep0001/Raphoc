use crate::parser::{Expr, Function, Item, Member, Program, Statement};
use std::collections::{HashMap, HashSet};

pub type ValueId = usize;
pub type BlockId = usize;

#[derive(Debug, Clone, PartialEq)]
pub enum Constant {
    Number(String),
    String(String),
    Character(String),
    Boolean(bool),
    Null,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Instruction {
    Constant { result: ValueId, value: Constant },
    Load { result: ValueId, name: String },
    LoadThis { result: ValueId },
    Store { name: String, value: ValueId },
    Unary { result: ValueId, operator: String, operand: ValueId },
    Binary { result: ValueId, operator: String, left: ValueId, right: ValueId },
    NewObject { result: ValueId, ty: String, arguments: Vec<ValueId> },
    GetField { result: ValueId, object: ValueId, name: String },
    /// Internal lvalue traversal; unlike GetField it preserves a nested struct place.
    GetFieldRef { result: ValueId, object: ValueId, name: String },
    SetField { object: ValueId, name: String, value: ValueId },
    Call { result: ValueId, callee: String, receiver: Option<ValueId>, arguments: Vec<ValueId> },
    CallIndirect { result: ValueId, callee: ValueId, arguments: Vec<ValueId> },
    MakeArray { result: ValueId, elements: Vec<ValueId> },
    GetIndex { result: ValueId, target: ValueId, index: ValueId },
    SetIndex { target: ValueId, index: ValueId, value: ValueId },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Terminator {
    Return(Option<ValueId>),
    Jump(BlockId),
    Branch { condition: ValueId, then_block: BlockId, else_block: BlockId },
    Unreachable,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BasicBlock {
    pub id: BlockId,
    pub instructions: Vec<Instruction>,
    pub terminator: Option<Terminator>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IrFunction {
    pub name: String,
    pub parameters: Vec<String>,
    pub parameter_types: Vec<String>,
    pub return_type: String,
    pub entry: BlockId,
    pub blocks: Vec<BasicBlock>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct IrModule {
    pub functions: Vec<IrFunction>,
    /// Struct declarations are value types; classes and interfaces remain reference types.
    pub struct_types: Vec<String>,
}

enum PreparedTarget {
    Name(String),
    ThisField(String),
    Field { object: ValueId, name: String },
    Index { target: ValueId, index: ValueId },
}

fn is_i64_min_magnitude(expression: &Expr) -> bool {
    let Expr::Number(value) = unlocated(expression) else { return false; };
    let normalized: String = value.chars().map(|character| match character {
        '۰'..='۹' => char::from_u32('0' as u32 + (character as u32 - '۰' as u32)).unwrap_or(character),
        '٠'..='٩' => char::from_u32('0' as u32 + (character as u32 - '٠' as u32)).unwrap_or(character),
        '٫' => '.',
        other => other,
    }).collect();
    let normalized = normalized.trim_end_matches(['l', 'L']);
    if normalized == "9223372036854775808" { return true; }
    let digits = normalized.strip_prefix("0x").or_else(|| normalized.strip_prefix("0X"))
        .map(|digits| (digits, 16))
        .or_else(|| normalized.strip_prefix("0b").or_else(|| normalized.strip_prefix("0B")).map(|digits| (digits, 2)))
        .or_else(|| normalized.strip_prefix("0o").or_else(|| normalized.strip_prefix("0O")).map(|digits| (digits, 8)));
    digits.and_then(|(digits, radix)| u64::from_str_radix(&digits.replace('_', ""), radix).ok())
        == Some(1u64 << 63)
}

fn unlocated(mut expression: &Expr) -> &Expr {
    while let Expr::Located { expression: inner, .. } = expression {
        expression = inner;
    }
    expression
}

struct FunctionLowerer {
    blocks: Vec<BasicBlock>,
    current: Option<BlockId>,
    next_value: ValueId,
    loops: Vec<(BlockId, BlockId)>,
    local_scopes: Vec<HashMap<String, String>>,
    next_local: usize,
    parameter_names: Vec<String>,
    fields: HashSet<String>,
    methods: HashSet<String>,
    static_methods: HashSet<String>,
    class_names: HashSet<String>,
    class_name: Option<String>,
}

impl FunctionLowerer {
    fn new(
        parameters: &[crate::parser::Parameter],
        fields: HashSet<String>,
        methods: HashSet<String>,
        static_methods: HashSet<String>,
        class_names: HashSet<String>,
        class_name: Option<String>,
    ) -> Self {
        let mut root = HashMap::new();
        let mut parameter_names = Vec::with_capacity(parameters.len());
        for (index, parameter) in parameters.iter().enumerate() {
            let internal = format!("$arg_{index}_{}", parameter.name);
            root.insert(parameter.name.clone(), internal.clone());
            parameter_names.push(internal);
        }
        Self {
            blocks: vec![BasicBlock { id: 0, instructions: Vec::new(), terminator: None }],
            current: Some(0),
            next_value: 0,
            loops: Vec::new(),
            local_scopes: vec![root],
            next_local: 0,
            parameter_names,
            fields,
            methods,
            static_methods,
            class_names,
            class_name,
        }
    }

    fn resolve_local(&self, name: &str) -> Option<String> {
        self.local_scopes.iter().rev().find_map(|scope| scope.get(name).cloned())
    }

    fn declare_local(&mut self, name: &str) -> String {
        let internal = format!("$local_{}_{}", self.next_local, name);
        self.next_local += 1;
        if let Some(scope) = self.local_scopes.last_mut() {
            scope.insert(name.to_string(), internal.clone());
        }
        internal
    }

    fn push_scope(&mut self) { self.local_scopes.push(HashMap::new()); }
    fn pop_scope(&mut self) {
        if self.local_scopes.len() > 1 { self.local_scopes.pop(); }
    }

    fn load_name(&mut self, name: &str) -> ValueId {
        if let Some(local) = self.resolve_local(name) {
            let result = self.new_value();
            self.emit(Instruction::Load { result, name: local });
            result
        } else if self.fields.contains(name) {
            let object = self.new_value();
            self.emit(Instruction::LoadThis { result: object });
            let result = self.new_value();
            self.emit(Instruction::GetField { result, object, name: name.to_string() });
            result
        } else {
            let result = self.new_value();
            self.emit(Instruction::Load { result, name: name.to_string() });
            result
        }
    }

    fn new_value(&mut self) -> ValueId {
        let value = self.next_value;
        self.next_value += 1;
        value
    }

    fn new_block(&mut self) -> BlockId {
        let id = self.blocks.len();
        self.blocks.push(BasicBlock { id, instructions: Vec::new(), terminator: None });
        id
    }

    fn switch_to(&mut self, block: BlockId) { self.current = Some(block); }

    fn emit(&mut self, instruction: Instruction) {
        if let Some(id) = self.current {
            self.blocks[id].instructions.push(instruction);
        }
    }

    fn terminate(&mut self, terminator: Terminator) {
        if let Some(id) = self.current {
            self.blocks[id].terminator = Some(terminator);
            self.current = None;
        }
    }

    fn lower_expression(&mut self, expression: &Expr) -> ValueId {
        match expression {
            Expr::Located { expression, .. } => self.lower_expression(expression),
            Expr::Number(value) => self.constant(Constant::Number(value.clone())),
            Expr::String(value) => self.constant(Constant::String(value.clone())),
            Expr::Character(value) => self.constant(Constant::Character(value.clone())),
            Expr::Boolean(value) => self.constant(Constant::Boolean(*value)),
            Expr::Null => self.constant(Constant::Null),
            Expr::Name(name) => self.load_name(name),
            Expr::This => {
                let result = self.new_value();
                self.emit(Instruction::LoadThis { result });
                result
            }
            Expr::New { ty, arguments } => {
                let arguments = arguments.iter().map(|arg| self.lower_expression(arg)).collect();
                let result = self.new_value();
                self.emit(Instruction::NewObject { result, ty: ty.clone(), arguments });
                result
            }
            Expr::Unary { operator, operand }
                if operator == "-" && is_i64_min_magnitude(operand) =>
            {
                // The positive magnitude of i64::MIN is one larger than i64::MAX.
                // Lower this one spelling directly as a signed constant so the
                // interpreter never has to represent the un-negated magnitude.
                self.constant(Constant::Number(format!("-{}", match unlocated(operand) {
                    Expr::Number(value) => value.clone(),
                    _ => unreachable!("the guard only matches integer literals"),
                })))
            }
            Expr::Unary { operator, operand }
                if matches!(operator.as_str(), "++" | "--" | "post++" | "post--") =>
            {
                // Prepare the destination once so indexed/member expressions are not
                // evaluated twice. Postfix expressions yield the previous value.
                let target = self.prepare_target(operand);
                let previous = self.load_prepared_target(&target);
                let one = self.constant(Constant::Number("1".into()));
                let result = self.new_value();
                let arithmetic = if operator.ends_with("++") { "+" } else { "-" };
                self.emit(Instruction::Binary {
                    result,
                    operator: arithmetic.into(),
                    left: previous,
                    right: one,
                });
                self.store_prepared_target(target, result);
                if operator.starts_with("post") { previous } else { result }
            }
            Expr::Unary { operator, operand } => {
                let operand = self.lower_expression(operand);
                let result = self.new_value();
                self.emit(Instruction::Unary { result, operator: operator.clone(), operand });
                result
            }
            Expr::Conditional { condition, when_true, when_false } => self.lower_conditional(condition, when_true, when_false),
            Expr::Binary { left, operator, right } if matches!(operator.as_str(), "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "&=" | "|=" | "^=" | "<<=" | ">>=") => {
                self.lower_assignment(left, operator, right)
            }
            Expr::Binary { left, operator, right } if operator == "&&" || operator == "||" => {
                self.lower_short_circuit(left, operator, right)
            }
            Expr::Binary { left, operator, right } => {
                let left = self.lower_expression(left);
                let right = self.lower_expression(right);
                let result = self.new_value();
                self.emit(Instruction::Binary { result, operator: operator.clone(), left, right });
                result
            }
            Expr::Member { object, name } => {
                let object = self.lower_expression(object);
                let result = self.new_value();
                self.emit(Instruction::GetField { result, object, name: name.clone() });
                result
            }
            Expr::Call { callee, arguments } => {
                match unlocated(callee) {
                    Expr::Name(name) => {
                        let static_target = self.class_name.as_ref().map(|class| format!("{class}::{name}"));
                        let is_static = static_target.as_ref().is_some_and(|target| self.static_methods.contains(target));
                        let receiver = if self.methods.contains(name) && !is_static {
                            let receiver = self.new_value();
                            self.emit(Instruction::LoadThis { result: receiver });
                            Some(receiver)
                        } else { None };
                        let arguments = arguments.iter().map(|arg| self.lower_expression(arg)).collect();
                        let result = self.new_value();
                        self.emit(Instruction::Call {
                            result,
                            callee: if is_static { static_target.unwrap() } else { name.clone() },
                            receiver,
                            arguments,
                        });
                        result
                    }
                    Expr::Member { object, name } => {
                        if let Expr::Name(class) = unlocated(object) {
                            let target = format!("{class}::{name}");
                            if self.static_methods.contains(&target) || self.class_names.contains(class) {
                                let arguments = arguments.iter().map(|arg| self.lower_expression(arg)).collect();
                                let result = self.new_value();
                                self.emit(Instruction::Call { result, callee: target, receiver: None, arguments });
                                return result;
                            }
                        }
                        let receiver = self.lower_expression(object);
                        let arguments = arguments.iter().map(|arg| self.lower_expression(arg)).collect();
                        let result = self.new_value();
                        self.emit(Instruction::Call { result, callee: name.clone(), receiver: Some(receiver), arguments });
                        result
                    }
                    _ => {
                        let callee = self.lower_expression(callee);
                        let arguments = arguments.iter().map(|arg| self.lower_expression(arg)).collect();
                        let result = self.new_value();
                        self.emit(Instruction::CallIndirect { result, callee, arguments });
                        result
                    }
                }
            }
            Expr::Group(inner) => self.lower_expression(inner),
            Expr::Array(elements) => {
                let elements = elements.iter().map(|element| self.lower_expression(element)).collect();
                let result = self.new_value();
                self.emit(Instruction::MakeArray { result, elements });
                result
            }
            Expr::Index { target, index } => {
                let target = self.lower_expression(target);
                let index = self.lower_expression(index);
                let result = self.new_value();
                self.emit(Instruction::GetIndex { result, target, index });
                result
            }
        }
    }

    fn lower_conditional(&mut self, condition: &Expr, when_true: &Expr, when_false: &Expr) -> ValueId {
        let condition_value = self.lower_expression(condition);
        let result_name = format!("$conditional_{}", self.next_value);
        let true_block = self.new_block();
        let false_block = self.new_block();
        let merge_block = self.new_block();
        self.terminate(Terminator::Branch {
            condition: condition_value,
            then_block: true_block,
            else_block: false_block,
        });

        self.switch_to(true_block);
        let true_value = self.lower_expression(when_true);
        self.emit(Instruction::Store { name: result_name.clone(), value: true_value });
        if self.current.is_some() { self.terminate(Terminator::Jump(merge_block)); }

        self.switch_to(false_block);
        let false_value = self.lower_expression(when_false);
        self.emit(Instruction::Store { name: result_name.clone(), value: false_value });
        if self.current.is_some() { self.terminate(Terminator::Jump(merge_block)); }

        self.switch_to(merge_block);
        let result = self.new_value();
        self.emit(Instruction::Load { result, name: result_name });
        result
    }

    fn lower_short_circuit(&mut self, left: &Expr, operator: &str, right: &Expr) -> ValueId {
        // Store the branch result in a compiler-generated temporary. This avoids
        // requiring a phi instruction while preserving lazy RHS evaluation.
        let left_value = self.lower_expression(left);
        let result_name = format!("$short_circuit_{}", self.next_value);
        let rhs_block = self.new_block();
        let bypass_block = self.new_block();
        let merge_block = self.new_block();

        let (then_block, else_block, bypass_value) = if operator == "&&" {
            (rhs_block, bypass_block, false)
        } else {
            (bypass_block, rhs_block, true)
        };
        self.terminate(Terminator::Branch {
            condition: left_value,
            then_block,
            else_block,
        });

        self.switch_to(bypass_block);
        let bypass = self.constant(Constant::Boolean(bypass_value));
        self.emit(Instruction::Store { name: result_name.clone(), value: bypass });
        self.terminate(Terminator::Jump(merge_block));

        self.switch_to(rhs_block);
        let right_value = self.lower_expression(right);
        self.emit(Instruction::Store { name: result_name.clone(), value: right_value });
        self.terminate(Terminator::Jump(merge_block));

        self.switch_to(merge_block);
        let result = self.new_value();
        self.emit(Instruction::Load { result, name: result_name });
        result
    }

    fn constant(&mut self, value: Constant) -> ValueId {
        let result = self.new_value();
        self.emit(Instruction::Constant { result, value });
        result
    }

    fn lower_lvalue_object(&mut self, expression: &Expr) -> ValueId {
        match expression {
            Expr::Located { expression, .. } | Expr::Group(expression) => self.lower_lvalue_object(expression),
            Expr::Member { object, name } => {
                let object = self.lower_lvalue_object(object);
                let result = self.new_value();
                self.emit(Instruction::GetFieldRef { result, object, name: name.clone() });
                result
            }
            _ => self.lower_expression(expression),
        }
    }

    fn prepare_target(&mut self, target: &Expr) -> PreparedTarget {
        match target {
            Expr::Located { expression, .. } => self.prepare_target(expression),
            Expr::Name(name) => {
                if let Some(local) = self.resolve_local(name) {
                    PreparedTarget::Name(local)
                } else if self.fields.contains(name) {
                    PreparedTarget::ThisField(name.clone())
                } else {
                    PreparedTarget::Name(name.clone())
                }
            },
            Expr::Member { object, name } => PreparedTarget::Field {
                object: self.lower_lvalue_object(object),
                name: name.clone(),
            },
            Expr::Index { target, index } => PreparedTarget::Index {
                target: self.lower_expression(target),
                index: self.lower_expression(index),
            },
            Expr::Group(inner) => self.prepare_target(inner),
            _ => PreparedTarget::Name(String::new()),
        }
    }

    fn load_prepared_target(&mut self, target: &PreparedTarget) -> ValueId {
        match target {
            PreparedTarget::Name(name) => {
                let result = self.new_value();
                self.emit(Instruction::Load { result, name: name.clone() });
                result
            }
            PreparedTarget::ThisField(name) => {
                let object = self.new_value();
                self.emit(Instruction::LoadThis { result: object });
                let result = self.new_value();
                self.emit(Instruction::GetField { result, object, name: name.clone() });
                result
            }
            PreparedTarget::Field { object, name } => {
                let result = self.new_value();
                self.emit(Instruction::GetField { result, object: *object, name: name.clone() });
                result
            }
            PreparedTarget::Index { target, index } => {
                let result = self.new_value();
                self.emit(Instruction::GetIndex { result, target: *target, index: *index });
                result
            }
        }
    }

    fn store_prepared_target(&mut self, target: PreparedTarget, value: ValueId) {
        match target {
            PreparedTarget::Name(name) => self.emit(Instruction::Store { name, value }),
            PreparedTarget::ThisField(name) => {
                let object = self.new_value();
                self.emit(Instruction::LoadThis { result: object });
                self.emit(Instruction::SetField { object, name, value });
            }
            PreparedTarget::Field { object, name } => self.emit(Instruction::SetField { object, name, value }),
            PreparedTarget::Index { target, index } => self.emit(Instruction::SetIndex { target, index, value }),
        }
    }

    fn lower_assignment(&mut self, left: &Expr, operator: &str, right: &Expr) -> ValueId {
        // Evaluate the destination once, before the right-hand side, as required by
        // the source language's left-to-right expression evaluation rule.
        let target = self.prepare_target(left);
        let previous = if operator == "=" { None } else { Some(self.load_prepared_target(&target)) };
        let right = self.lower_expression(right);
        let value = if let Some(previous) = previous {
            let result = self.new_value();
            self.emit(Instruction::Binary {
                result,
                operator: operator.trim_end_matches('=').to_string(),
                left: previous,
                right,
            });
            result
        } else {
            right
        };
        self.store_prepared_target(target, value);
        value
    }

    fn lower_scoped_statement(&mut self, statement: &Statement) {
        fn is_block(statement: &Statement) -> bool {
            match statement {
                Statement::Located { statement, .. } => is_block(statement),
                Statement::Block(_) => true,
                _ => false,
            }
        }
        if is_block(statement) {
            self.lower_statement(statement);
        } else {
            self.push_scope();
            self.lower_statement(statement);
            self.pop_scope();
        }
    }

    fn lower_statement(&mut self, statement: &Statement) {
        if self.current.is_none() { return; }
        match statement {
            Statement::Located { statement, .. } => self.lower_statement(statement),
            Statement::Block(statements) => {
                self.push_scope();
                for statement in statements { self.lower_statement(statement); }
                self.pop_scope();
            }
            Statement::Return(value) => {
                let value = value.as_ref().map(|value| self.lower_expression(value));
                self.terminate(Terminator::Return(value));
            }
            Statement::Variable { name, initializer, .. } => {
                let value = initializer.as_ref().map(|initializer| self.lower_expression(initializer));
                let local = self.declare_local(name);
                if let Some(value) = value {
                    self.emit(Instruction::Store { name: local, value });
                }
            }
            Statement::If { condition, then_branch, else_branch } => {
                let condition = self.lower_expression(condition);
                let then_block = self.new_block();
                let else_block = self.new_block();
                let merge_block = self.new_block();
                self.terminate(Terminator::Branch { condition, then_block, else_block });

                self.switch_to(then_block);
                self.lower_scoped_statement(then_branch);
                let then_falls_through = self.current.is_some();
                if then_falls_through { self.terminate(Terminator::Jump(merge_block)); }

                self.switch_to(else_block);
                if let Some(branch) = else_branch { self.lower_scoped_statement(branch); }
                let else_falls_through = self.current.is_some();
                if else_falls_through { self.terminate(Terminator::Jump(merge_block)); }

                if then_falls_through || else_falls_through {
                    self.switch_to(merge_block);
                } else {
                    self.blocks[merge_block].terminator = Some(Terminator::Unreachable);
                    self.current = None;
                }
            }
            Statement::DoWhile { body, condition } => {
                let body_block = self.new_block();
                let condition_block = self.new_block();
                let exit_block = self.new_block();
                self.terminate(Terminator::Jump(body_block));

                self.loops.push((exit_block, condition_block));
                self.switch_to(body_block);
                self.lower_scoped_statement(body);
                if self.current.is_some() { self.terminate(Terminator::Jump(condition_block)); }

                self.switch_to(condition_block);
                let condition = self.lower_expression(condition);
                self.terminate(Terminator::Branch {
                    condition,
                    then_block: body_block,
                    else_block: exit_block,
                });
                self.loops.pop();
                self.switch_to(exit_block);
            }
            Statement::While { condition, body } => {
                let condition_block = self.new_block();
                let body_block = self.new_block();
                let exit_block = self.new_block();
                self.terminate(Terminator::Jump(condition_block));

                self.switch_to(condition_block);
                let condition = self.lower_expression(condition);
                self.terminate(Terminator::Branch {
                    condition,
                    then_block: body_block,
                    else_block: exit_block,
                });

                self.loops.push((exit_block, condition_block));
                self.switch_to(body_block);
                self.lower_scoped_statement(body);
                if self.current.is_some() { self.terminate(Terminator::Jump(condition_block)); }
                self.loops.pop();
                self.switch_to(exit_block);
            }
            Statement::For { initializer, condition, increment, body } => {
                self.push_scope();
                if let Some(initializer) = initializer { self.lower_statement(initializer); }
                let condition_block = self.new_block();
                let body_block = self.new_block();
                let increment_block = self.new_block();
                let exit_block = self.new_block();
                self.terminate(Terminator::Jump(condition_block));

                self.switch_to(condition_block);
                if let Some(condition) = condition {
                    let condition = self.lower_expression(condition);
                    self.terminate(Terminator::Branch { condition, then_block: body_block, else_block: exit_block });
                } else {
                    self.terminate(Terminator::Jump(body_block));
                }

                self.loops.push((exit_block, increment_block));
                self.switch_to(body_block);
                self.lower_scoped_statement(body);
                if self.current.is_some() { self.terminate(Terminator::Jump(increment_block)); }

                self.switch_to(increment_block);
                if let Some(increment) = increment { self.lower_expression(increment); }
                self.terminate(Terminator::Jump(condition_block));
                self.loops.pop();
                self.switch_to(exit_block);
                self.pop_scope();
            }
            Statement::Break => {
                if let Some((break_block, _)) = self.loops.last().copied() {
                    self.terminate(Terminator::Jump(break_block));
                }
            }
            Statement::Continue => {
                if let Some((_, continue_block)) = self.loops.last().copied() {
                    self.terminate(Terminator::Jump(continue_block));
                }
            }
            Statement::Expression(expression) => { self.lower_expression(expression); }
        }
    }

    fn finish(mut self, function: &Function, name: String) -> IrFunction {
        for statement in &function.body { self.lower_statement(statement); }
        if self.current.is_some() { self.terminate(Terminator::Return(None)); }
        IrFunction {
            name,
            parameters: self.parameter_names,
            parameter_types: function.parameters.iter().map(|parameter| parameter.ty.clone()).collect(),
            return_type: function.return_type.clone(),
            entry: 0,
            blocks: self.blocks,
        }
    }
}

fn lower_function(
    function: &Function,
    name: String,
    fields: HashSet<String>,
    methods: HashSet<String>,
    static_methods: HashSet<String>,
    class_names: HashSet<String>,
    class_name: Option<String>,
) -> IrFunction {
    FunctionLowerer::new(&function.parameters, fields, methods, static_methods, class_names, class_name).finish(function, name)
}

fn class_field_names(members: &[Member]) -> HashSet<String> {
    members.iter().filter_map(|member| match member {
        Member::Field { name, .. } | Member::Property { name, .. } => Some(name.clone()),
        _ => None,
    }).collect()
}

fn default_field_value(ty: &str, struct_types: &HashSet<String>) -> Expr {
    if struct_types.contains(ty) {
        return Expr::New { ty: ty.to_string(), arguments: Vec::new() };
    }
    match ty {
        "int" | "عدد" => Expr::Number("0".into()),
        "float" | "اعشاری" | "double" | "دوریز" => Expr::Number("0.0".into()),
        "bool" | "درست‌نما" => Expr::Boolean(false),
        "char" | "نویسه" => Expr::Character("'\\0'".into()),
        _ => Expr::Null,
    }
}

fn field_initializers(members: &[Member], struct_types: &HashSet<String>) -> Vec<Statement> {
    members.iter().filter_map(|member| {
        let (name, value) = match member {
            Member::Field { name, ty, initializer } => {
                (name, initializer.clone().unwrap_or_else(|| default_field_value(ty, struct_types)))
            }
            Member::Property { name, ty, .. } => (name, default_field_value(ty, struct_types)),
            _ => return None,
        };
        Some(Statement::Expression(Expr::Binary {
            left: Box::new(Expr::Member {
                object: Box::new(Expr::This),
                name: name.clone(),
            }),
            operator: "=".into(),
            right: Box::new(value),
        }))
    }).collect()
}

fn collect_initialization_statements(
    name: &str,
    definitions: &HashMap<String, (Option<String>, Vec<Member>)>,
    visiting: &mut HashSet<String>,
    include_constructor: bool,
    struct_types: &HashSet<String>,
) -> Vec<Statement> {
    if !visiting.insert(name.to_string()) {
        return Vec::new();
    }
    let Some((base, members)) = definitions.get(name) else {
        visiting.remove(name);
        return Vec::new();
    };
    let mut statements = base.as_deref()
        .map(|base| collect_initialization_statements(base, definitions, visiting, true, struct_types))
        .unwrap_or_default();
    statements.extend(field_initializers(members, struct_types));

    let constructors: Vec<_> = members.iter().filter_map(|member| match member {
        Member::Constructor { parameters, body } => Some((parameters, body)),
        _ => None,
    }).collect();
    if include_constructor && !constructors.is_empty() {
        if let Some((_, body)) = constructors.iter().find(|(parameters, _)| parameters.is_empty()) {
            statements.extend((*body).clone());
        }
    }
    visiting.remove(name);
    statements
}

fn collect_class_members(
    name: &str,
    definitions: &HashMap<String, (Option<String>, Vec<Member>)>,
    visiting: &mut HashSet<String>,
) -> Vec<Member> {
    if !visiting.insert(name.to_string()) {
        return Vec::new();
    }
    let Some((base, members)) = definitions.get(name) else {
        visiting.remove(name);
        return Vec::new();
    };
    let mut result = base.as_deref()
        .map(|base| collect_class_members(base, definitions, visiting))
        .unwrap_or_default();
    result.extend(members.iter().cloned());
    visiting.remove(name);
    result
}

pub fn lower(program: &Program) -> IrModule {
    let mut module = IrModule::default();
    module.struct_types = program.items.iter().filter_map(|item| match item {
        Item::Struct { name, .. } => Some(name.clone()),
        _ => None,
    }).collect();
    let struct_types: HashSet<String> = module.struct_types.iter().cloned().collect();
    let definitions: HashMap<String, (Option<String>, Vec<Member>)> = program.items.iter()
        .filter_map(|item| match item {
            Item::Class { name, base, members, .. } =>
                Some((name.clone(), (base.clone(), members.clone()))),
            Item::Struct { name, members, .. } =>
                Some((name.clone(), (None, members.clone()))),
            _ => None,
        })
        .collect();
    // Static calls are also emitted from top-level functions, so the lowering
    // context must know every concrete type's static method targets.
    let mut static_methods = HashSet::new();
    for name in definitions.keys() {
        let all_members = collect_class_members(name, &definitions, &mut HashSet::new());
        for member in all_members {
            if let Member::Method(function) = member {
                if function.is_static {
                    static_methods.insert(format!("{name}::{}", function.name));
                }
            }
        }
    }

    for item in &program.items {
        match item {
            Item::Function(function) => {
                module.functions.push(lower_function(function, function.name.clone(), HashSet::new(), HashSet::new(), static_methods.clone(), definitions.keys().cloned().collect(), None));
            }
            Item::Class { name, members, .. } | Item::Struct { name, members, .. } => {
                // Lower the complete inherited member set into each concrete type.
                // Runtime dispatch is keyed by the receiver's concrete type, so
                // inherited methods need concrete-type entries and inherited fields
                // must be initialized on the child object.
                let all_members = collect_class_members(name, &definitions, &mut HashSet::new());
                let fields = class_field_names(&all_members);
                let methods: HashSet<String> = all_members.iter().filter_map(|member| match member {
                    Member::Method(function) => Some(function.name.clone()),
                    _ => None,
                }).collect();
                let initializers = collect_initialization_statements(name, &definitions, &mut HashSet::new(), false, &struct_types);
                let constructors: Vec<_> = members.iter().filter_map(|member| {
                    if let Member::Constructor { parameters, body } = member {
                        let mut combined = initializers.clone();
                        combined.extend(body.clone());
                        Some((parameters.clone(), combined))
                    } else { None }
                }).collect();

                for (index, member) in all_members.iter().enumerate() {
                    if let Member::Method(function) = member {
                        let overridden_later = all_members[index + 1..].iter().any(|candidate| {
                            matches!(candidate, Member::Method(other)
                                if other.name == function.name
                                && other.parameters.iter().map(|p| &p.ty).eq(function.parameters.iter().map(|p| &p.ty)))
                        });
                        if !overridden_later {
                            module.functions.push(lower_function(
                                function,
                                format!("{name}::{}", function.name),
                                fields.clone(),
                                methods.clone(),
                                static_methods.clone(),
                                definitions.keys().cloned().collect(),
                                Some(name.clone()),
                            ));
                        }
                    }
                }

                if constructors.is_empty() {
                    let function = Function {
                        name: name.clone(),
                        return_type: "void".into(),
                        parameters: Vec::new(),
                        body: initializers,
                        line: 1,
                        column: 1,
                        is_static: false,
                    };
                    module.functions.push(lower_function(&function, format!("{name}::new"), fields.clone(), methods.clone(), static_methods.clone(), definitions.keys().cloned().collect(), Some(name.clone())));
                } else {
                    for (parameters, body) in constructors {
                        let function = Function {
                            name: name.clone(),
                            return_type: "void".into(),
                            parameters,
                            body,
                            line: 1,
                            column: 1,
                            is_static: false,
                        };
                        module.functions.push(lower_function(&function, format!("{name}::new"), fields.clone(), methods.clone(), static_methods.clone(), definitions.keys().cloned().collect(), Some(name.clone())));
                    }
                }
            }
            Item::Interface { .. } | Item::Import(_) => {}
        }
    }
    module
}

#[cfg(test)]
mod tests {
    use crate::{lexer::lex, parser::Parser};
    use super::{lower, Instruction, Terminator};

    fn lower_source(source: &str) -> super::IrModule {
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        lower(&program)
    }

    #[test]
    fn lowers_function_values_and_return() {
        let module = lower_source("عدد جمع(عدد الف، عدد ب) { بازگردان الف + ب؛ }");
        let function = &module.functions[0];
        assert!(function.blocks.iter().flat_map(|block| &block.instructions).any(|instruction| matches!(instruction, Instruction::Binary { operator, .. } if operator == "+")));
        assert!(function.blocks.iter().any(|block| matches!(block.terminator, Some(Terminator::Return(Some(_))))));
    }

    #[test]
    fn lowers_logical_and_with_a_lazy_rhs_block() {
        let module = lower_source("درست‌نما بررسی(درست‌نما چپ) { بازگردان چپ && تابع_جانبی()؛ }");
        let function = &module.functions[0];
        assert!(function.blocks.iter().any(|block| matches!(block.terminator, Some(Terminator::Branch { .. }))));
        let rhs_call_block = function.blocks.iter().position(|block| {
            block.instructions.iter().any(|instruction| matches!(instruction, Instruction::Call { callee, .. } if callee == "تابع_جانبی"))
        }).unwrap();
        let entry = function.blocks.iter().find(|block| block.id == function.entry).unwrap();
        let branch = entry.terminator.as_ref().unwrap();
        assert!(matches!(branch, Terminator::Branch { then_block, else_block, .. } if *then_block == rhs_call_block || *else_block == rhs_call_block));
    }

    #[test]
    fn lowers_logical_or_with_a_lazy_rhs_block() {
        let module = lower_source("درست‌نما بررسی(درست‌نما چپ) { بازگردان چپ || تابع_جانبی()؛ }");
        let function = &module.functions[0];
        assert!(function.blocks.iter().any(|block| matches!(block.terminator, Some(Terminator::Branch { .. }))));
        assert!(function.blocks.iter().any(|block| block.instructions.iter().any(|instruction| matches!(instruction, Instruction::Call { callee, .. } if callee == "تابع_جانبی"))));
    }

    #[test]
    fn evaluates_method_receiver_before_arguments() {
        let module = lower_source("تهی اجرا() { نو سازنده().روش(آرگومان())؛ }");
        let function = &module.functions[0];
        let instructions = &function.blocks[0].instructions;
        let receiver_index = instructions.iter().position(|instruction| matches!(instruction, Instruction::NewObject { .. })).unwrap();
        let argument_index = instructions.iter().position(|instruction| matches!(instruction, Instruction::Call { callee, .. } if callee == "آرگومان")).unwrap();
        assert!(receiver_index < argument_index);
    }

    #[test]
    fn lowers_if_else_into_control_flow_blocks() {
        let module = lower_source("تهی اجرا(درست‌نما شرط) { اگر (شرط) { بازگردان؛ } وگرنه { بازگردان؛ } }");
        let function = &module.functions[0];
        assert!(function.blocks.iter().any(|block| matches!(block.terminator, Some(Terminator::Branch { .. }))));
        assert!(function.blocks.iter().filter(|block| matches!(block.terminator, Some(Terminator::Return(None)))).count() == 2);
    }

    #[test]
    fn lowers_do_while_with_body_first_and_continue_to_condition() {
        let module = lower_source("تهی اجرا() { عدد شمار = ۰؛ انجام { شمار++؛ اگر (شمار < ۲) ادامه؛ } تاوقتی (شمار < ۴)؛ }");
        let function = &module.functions[0];
        let entry = function.blocks.iter().find(|block| block.id == function.entry).unwrap();
        let body_id = match entry.terminator { Some(Terminator::Jump(target)) => target, _ => panic!("do-while must enter its body first") };
        let body = function.blocks.iter().find(|block| block.id == body_id).unwrap();
        assert!(body.instructions.iter().any(|instruction| matches!(instruction, Instruction::Binary { operator, .. } if operator == "+")));
        let condition_block = function.blocks.iter().find(|block| matches!(block.terminator, Some(Terminator::Branch { .. }))).unwrap();
        assert!(function.blocks.iter().any(|block| matches!(block.terminator, Some(Terminator::Jump(target)) if target == condition_block.id)));
    }

    #[test]
    fn lowers_loop_break_and_continue_edges() {
        let module = lower_source("تهی اجرا() { تاوقتی (درست) { اگر (نادرست) { ادامه؛ } بشکن؛ } }");
        let function = &module.functions[0];
        assert!(function.blocks.iter().filter(|block| matches!(block.terminator, Some(Terminator::Jump(_)))).count() >= 3);
    }

    #[test]
    fn lowers_default_and_explicit_field_initializers_into_constructors() {
        let source = "رده بازیکن { عدد جان = ۱۰۰؛ درست‌نما زنده؛ بازیکن(عدد آغازین) { این.جان = آغازین؛ } }";
        let module = lower_source(source);
        let constructor = module.functions.iter().find(|f| f.name == "بازیکن::new").unwrap();
        assert!(constructor.blocks.iter().flat_map(|b| &b.instructions).any(|i| matches!(i, Instruction::SetField { name, .. } if name == "جان")));
        assert!(constructor.blocks.iter().flat_map(|b| &b.instructions).any(|i| matches!(i, Instruction::SetField { name, .. } if name == "زنده")));
    }

    #[test]
    fn initializes_nested_struct_fields_with_zero_values() {
        let module = lower_source("ساختار نقطه { عدد x؛ } ساختار قاب { نقطه درون؛ } تهی آغاز() { قاب مورد = نو قاب()؛ چاپ(مورد.درون.x)؛ }");
        assert_eq!(crate::interpreter::run(&module).unwrap(), "0\n");
    }

    #[test]
    fn does_not_emit_interface_signatures_as_executable_functions() {
        let module = lower_source("پیمان قابل‌حرکت { تهی حرکت(); }");
        assert!(module.functions.is_empty());
    }

    #[test]
    fn lowers_methods_and_constructors() {
        let module = lower_source("رده بازیکن { بازیکن() {} تهی حرکت() {} }");
        assert!(module.functions.iter().any(|function| function.name == "بازیکن::new"));
        assert!(module.functions.iter().any(|function| function.name == "بازیکن::حرکت"));
    }
}
