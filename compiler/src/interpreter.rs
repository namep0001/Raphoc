use crate::ir::{Constant, Instruction, IrFunction, IrModule, Terminator, ValueId};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::rc::Rc;

const MAX_CALL_DEPTH: usize = 256;
const MAX_STEPS: usize = 1_000_000;

#[derive(Clone, Debug)]
enum Value {
    Int(i64), Float(f32), Double(f64), Bool(bool), String(String), Character(char), Null,
    Array(Rc<RefCell<Vec<Value>>>),
    Object(Rc<RefCell<(String, HashMap<String, Value>)>>),
}

impl Value {
    fn number(&self) -> Result<f64, RuntimeError> {
        match self { Self::Int(v) => Ok(*v as f64), Self::Float(v) => Ok(*v as f64), Self::Double(v) => Ok(*v),
            _ => Err(RuntimeError::new("عملگر عددی به عدد نیاز دارد")) }
    }
    fn integer(&self) -> Result<i64, RuntimeError> {
        match self { Self::Int(v) => Ok(*v), _ => Err(RuntimeError::new("نمایه باید عدد صحیح باشد")) }
    }
    fn boolean(&self) -> Result<bool, RuntimeError> {
        match self { Self::Bool(v) => Ok(*v), _ => Err(RuntimeError::new("شرط باید درست‌نما باشد")) }
    }
    fn display(&self) -> String {
        match self {
            Self::Int(v) => v.to_string(), Self::Float(v) => v.to_string(), Self::Double(v) => v.to_string(),
            Self::Bool(v) => if *v { "درست".into() } else { "نادرست".into() },
            Self::String(v) => v.clone(), Self::Character(v) => v.to_string(),
            Self::Null => "تهی‌ارجاع".into(),
            Self::Array(v) => format!("[{}]", v.borrow().iter().map(Self::display).collect::<Vec<_>>().join(", ")),
            Self::Object(v) => format!("<{}>", v.borrow().0),
        }
    }
    fn equals(&self, other: &Self, struct_types: &HashSet<String>) -> bool {
        fn integer_equals_float(integer: i64, float: f64) -> bool {
            // A cast alone can round large integers or saturate at i64 bounds.
            // Require an exact, finite, integral round-trip instead.
            float.is_finite()
                && float.fract() == 0.0
                && float >= i64::MIN as f64
                && float < 9_223_372_036_854_775_808.0
                && integer == float as i64
                && (float as i64) as f64 == float
        }
        match (self, other) {
            (Self::Int(a), Self::Int(b)) => a == b,
            (Self::Float(a), Self::Float(b)) => a == b,
            (Self::Double(a), Self::Double(b)) => a == b,
            (Self::Float(a), Self::Double(b)) => (*a as f64) == *b,
            (Self::Double(a), Self::Float(b)) => *a == (*b as f64),
            (Self::Int(a), Self::Float(b)) => integer_equals_float(*a, *b as f64),
            (Self::Float(a), Self::Int(b)) => integer_equals_float(*b, *a as f64),
            (Self::Int(a), Self::Double(b)) => integer_equals_float(*a, *b),
            (Self::Double(a), Self::Int(b)) => integer_equals_float(*b, *a),
            (Self::Bool(a), Self::Bool(b)) => a == b,
            (Self::String(a), Self::String(b)) => a == b,
            (Self::Character(a), Self::Character(b)) => a == b,
            (Self::Null, Self::Null) => true,
            (Self::Array(a), Self::Array(b)) => Rc::ptr_eq(a, b),
            (Self::Object(a), Self::Object(b)) => {
                let left = a.borrow();
                let right = b.borrow();
                if left.0 == right.0 && struct_types.contains(&left.0) {
                    left.1.len() == right.1.len()
                        && left.1.iter().all(|(name, value)| {
                            right.1.get(name).is_some_and(|other| value.equals(other, struct_types))
                        })
                } else {
                    Rc::ptr_eq(a, b)
                }
            },
            _ => false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RuntimeError { pub message: String }
impl RuntimeError { fn new(message: impl Into<String>) -> Self { Self { message: message.into() } } }
impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.message) }
}
impl std::error::Error for RuntimeError {}

fn argument_conversion_cost(value: &Value, target_type: &str) -> Option<u32> {
    let target_type = target_type.trim();
    if target_type.ends_with("[]") {
        return if matches!(value, Value::Array(_)) { Some(0) } else if matches!(value, Value::Null) { Some(4) } else { None };
    }
    match target_type {
        "int" | "عدد" => if matches!(value, Value::Int(_)) { Some(0) } else { None },
        "float" | "اعشاری" => match value { Value::Float(_) => Some(0), Value::Int(_) => Some(1), _ => None },
        "double" | "دوریز" => match value { Value::Double(_) => Some(0), Value::Float(_) => Some(1), Value::Int(_) => Some(2), _ => None },
        "bool" | "درست‌نما" => if matches!(value, Value::Bool(_)) { Some(0) } else { None },
        "string" | "رشته" => if matches!(value, Value::String(_)) { Some(0) } else if matches!(value, Value::Null) { Some(4) } else { None },
        "char" | "نویسه" => if matches!(value, Value::Character(_)) { Some(0) } else { None },
        _ => match value {
            Value::Object(object) if object.borrow().0 == target_type => Some(0),
            Value::Null => Some(4),
            _ => None,
        },
    }
}

struct Interpreter<'a> {
    functions: HashMap<&'a str, Vec<&'a IrFunction>>,
    struct_types: HashSet<String>,
    steps: usize,
    depth: usize,
    output: String,
}

impl<'a> Interpreter<'a> {
    fn new(module: &'a IrModule) -> Self {
        let mut functions: HashMap<&str, Vec<&IrFunction>> = HashMap::new();
        for f in &module.functions { functions.entry(&f.name).or_default().push(f); }
        Self {
            functions,
            struct_types: module.struct_types.iter().cloned().collect(),
            steps: 0,
            depth: 0,
            output: String::new(),
        }
    }
    fn copy_value(&self, value: &Value) -> Value {
        fn copy_struct(value: &Value, struct_types: &HashSet<String>, visiting: &mut HashSet<usize>) -> Value {
            match value {
                Value::Object(object) => {
                    let pointer = Rc::as_ptr(object) as usize;
                    let borrowed = object.borrow();
                    if !struct_types.contains(&borrowed.0) || !visiting.insert(pointer) {
                        return value.clone();
                    }
                    let name = borrowed.0.clone();
                    let fields = borrowed.1.iter()
                        .map(|(field, value)| (field.clone(), copy_struct(value, struct_types, visiting)))
                        .collect();
                    visiting.remove(&pointer);
                    Value::Object(Rc::new(RefCell::new((name, fields))))
                }
                _ => value.clone(),
            }
        }
        copy_struct(value, &self.struct_types, &mut HashSet::new())
    }
    fn tick(&mut self) -> Result<(), RuntimeError> {
        self.steps += 1;
        if self.steps > MAX_STEPS { Err(RuntimeError::new("حد اجرای یک میلیون گام رد شد")) } else { Ok(()) }
    }
    fn invoke(&mut self, f: &'a IrFunction, args: Vec<Value>, receiver: Option<Value>) -> Result<Value, RuntimeError> {
        if self.depth >= MAX_CALL_DEPTH { return Err(RuntimeError::new("بیشینهٔ عمق فراخوانی بازگشتی رد شد")); }
        if args.len() != f.parameters.len() {
            return Err(RuntimeError::new(format!("تابع {} تعداد ورودی نادرست دارد", f.name)));
        }
        self.depth += 1;
        let args = args.iter().map(|value| self.copy_value(value)).collect();
        let result = self.execute(f, args, receiver);
        self.depth -= 1;
        result
    }
    fn call(&mut self, name: &str, receiver: Option<Value>, args: Vec<Value>) -> Result<Value, RuntimeError> {
        let qualified = match &receiver {
            Some(Value::Object(o)) => format!("{}::{name}", o.borrow().0),
            _ => name.to_string(),
        };
        let candidates = if receiver.is_some() {
            self.functions.get(qualified.as_str())
        } else {
            self.functions.get(name)
        };

        if candidates.is_none() && receiver.is_none() && matches!(name, "print" | "println" | "Print" | "چاپ") {
            self.output.push_str(&args.iter().map(Value::display).collect::<Vec<_>>().join(" "));
            if name != "print" { self.output.push('\n'); }
            return Ok(Value::Null);
        }

        let candidates = candidates.ok_or_else(|| RuntimeError::new(format!("تابع «{qualified}» پیدا نشد")))?;
        let mut matches: Vec<(&IrFunction, u32)> = candidates.iter().copied().filter_map(|function| {
            if function.parameters.len() != args.len() { return None; }
            if function.parameter_types.len() != args.len() {
                return Some((function, u32::MAX / 2));
            }
            let mut score = 0u32;
            for (argument, parameter_type) in args.iter().zip(&function.parameter_types) {
                score = score.checked_add(argument_conversion_cost(argument, parameter_type)?)?;
            }
            Some((function, score))
        }).collect();

        if matches.is_empty() {
            return Err(RuntimeError::new(format!("هیچ سربار سازگاری برای «{qualified}» با {} ورودی پیدا نشد", args.len())));
        }
        let best_score = matches.iter().map(|(_, score)| *score).min().unwrap_or(u32::MAX);
        matches.retain(|(_, score)| *score == best_score);
        if matches.len() != 1 {
            return Err(RuntimeError::new(format!("فراخوانی «{qualified}» با این گونه‌های ورودی مبهم است")));
        }
        self.invoke(matches[0].0, args, receiver)
    }
    fn execute(&mut self, f: &'a IrFunction, args: Vec<Value>, receiver: Option<Value>) -> Result<Value, RuntimeError> {
        let mut locals: HashMap<String, Value> = f.parameters.iter().cloned().zip(args).collect();
        let mut values: HashMap<ValueId, Value> = HashMap::new();

        // Resolve block IDs once per invocation. A linear scan on every branch
        // makes loop-heavy programs pay O(block_count) for each block transfer.
        // Preserve the first block for duplicate IDs, matching the old find().
        let mut blocks = HashMap::with_capacity(f.blocks.len());
        for block in &f.blocks {
            blocks.entry(block.id).or_insert(block);
        }

        let mut block_id = f.entry;
        loop {
            self.tick()?;
            let block = blocks.get(&block_id).copied()
                .ok_or_else(|| RuntimeError::new("بلوک IR پیدا نشد"))?;
            for ins in &block.instructions {
                self.tick()?;
                match ins {
                    Instruction::Constant { result, value } => { values.insert(*result, constant(value)?); }
                    Instruction::Load { result, name } => {
                        let value = locals.get(name).cloned().or_else(|| receiver.as_ref().and_then(|r| match r {
                            Value::Object(o) => o.borrow().1.get(name).map(|value| self.copy_value(value)), _ => None,
                        })).ok_or_else(|| RuntimeError::new(format!("متغیر «{name}» مقداردهی نشده است")))?;
                        values.insert(*result, value);
                    }
                    Instruction::LoadThis { result } => {
                        values.insert(*result, receiver.clone().ok_or_else(|| RuntimeError::new("این بیرون از روش نمونه‌ای استفاده شده است"))?);
                    }
                    Instruction::Store { name, value } => { locals.insert(name.clone(), self.copy_value(get(&values, *value)?)); }
                    Instruction::Unary { result, operator, operand } => {
                        let v = get(&values, *operand)?;
                        let out = match operator.as_str() {
                            "!" => Value::Bool(!v.boolean()?),
                            "+" => v.clone(),
                            "-" => match v { Value::Int(n) => Value::Int(n.checked_neg().ok_or_else(|| RuntimeError::new("سرریز عدد صحیح"))?), Value::Float(n) => Value::Float(-n), Value::Double(n) => Value::Double(-n), _ => return Err(RuntimeError::new("عملگر منفی به عدد نیاز دارد")) },
                            "~" => match v { Value::Int(n) => Value::Int(!n), _ => return Err(RuntimeError::new("نقیض بیتی به عدد صحیح نیاز دارد")) },
                            _ => return Err(RuntimeError::new("عملگر یکانی پشتیبانی نمی‌شود")),
                        };
                        values.insert(*result, out);
                    }
                    Instruction::Binary { result, operator, left, right } => {
                        let a = get(&values, *left)?.clone();
                        let b = get(&values, *right)?.clone();
                        values.insert(*result, binary(operator, a, b, &self.struct_types)?);
                    }
                    Instruction::NewObject { result, ty, arguments } => {
                        let args = arguments.iter().map(|id| get(&values, *id).cloned()).collect::<Result<Vec<_>, _>>()?;
                        let object = Value::Object(Rc::new(RefCell::new((ty.clone(), HashMap::new()))));
                        let constructor = format!("{ty}::new");
                        if self.functions.contains_key(constructor.as_str()) {
                            self.call("new", Some(object.clone()), args)?;
                        } else if !args.is_empty() {
                            return Err(RuntimeError::new(format!("سازندهٔ «{ty}» در زمان اجرا پیدا نشد")));
                        }
                        values.insert(*result, object);
                    }
                    Instruction::GetField { result, object, name } => {
                        let object = get(&values, *object)?;
                        let value = match object {
                            Value::Object(o) => self.copy_value(&o.borrow().1.get(name).cloned().ok_or_else(|| RuntimeError::new(format!("ویژگی «{name}» مقداردهی نشده است")))?),
                            Value::Null => return Err(RuntimeError::new("دسترسی به ویژگی از راه ارجاع تهی")),
                            _ => return Err(RuntimeError::new("این مقدار شیء نیست")),
                        };
                        values.insert(*result, value);
                    }
                    Instruction::GetFieldRef { result, object, name } => {
                        let object = get(&values, *object)?;
                        let value = match object {
                            Value::Object(o) => o.borrow().1.get(name).cloned().ok_or_else(|| RuntimeError::new(format!("ویژگی «{name}» مقداردهی نشده است")))?,
                            Value::Null => return Err(RuntimeError::new("دسترسی به ویژگی از راه ارجاع تهی")),
                            _ => return Err(RuntimeError::new("این مقدار شیء نیست")),
                        };
                        values.insert(*result, value);
                    }
                    Instruction::SetField { object, name, value } => {
                        let object = get(&values, *object)?.clone();
                        let value = self.copy_value(get(&values, *value)?);
                        match object { Value::Object(o) => { o.borrow_mut().1.insert(name.clone(), value); }, _ => return Err(RuntimeError::new("تغییر ویژگی تنها برای شیء مجاز است")) }
                    }
                    Instruction::Call { result, callee, receiver: target, arguments } => {
                        let receiver = target.map(|id| get(&values, id).cloned()).transpose()?;
                        let args = arguments.iter().map(|id| get(&values, *id).cloned()).collect::<Result<Vec<_>, _>>()?;
                        let value = self.call(callee, receiver, args)?;
                        values.insert(*result, value);
                    }
                    Instruction::CallIndirect { .. } => return Err(RuntimeError::new("فراخوانی غیرمستقیم هنوز پیاده‌سازی نشده است")),
                    Instruction::MakeArray { result, elements } => {
                        let items = elements.iter().map(|id| get(&values, *id).map(|value| self.copy_value(value))).collect::<Result<Vec<_>, _>>()?;
                        values.insert(*result, Value::Array(Rc::new(RefCell::new(items))));
                    }
                    Instruction::GetIndex { result, target, index } => {
                        let target = get(&values, *target)?;
                        let index = usize::try_from(get(&values, *index)?.integer()?).unwrap_or(usize::MAX);
                        let value = match target {
                            Value::Array(a) => self.copy_value(a.borrow().get(index).ok_or_else(|| RuntimeError::new("نمایهٔ آرایه بیرون از محدوده است"))?),
                            Value::String(s) => s.chars().nth(index).map(Value::Character).ok_or_else(|| RuntimeError::new("نمایهٔ رشته بیرون از محدوده است"))?,
                            _ => return Err(RuntimeError::new("فقط آرایه و رشته قابل نمایه‌گذاری هستند")),
                        };
                        values.insert(*result, value);
                    }
                    Instruction::SetIndex { target, index, value } => {
                        let target = get(&values, *target)?.clone();
                        let index = usize::try_from(get(&values, *index)?.integer()?).unwrap_or(usize::MAX);
                        let value = self.copy_value(get(&values, *value)?);
                        match target {
                            Value::Array(a) => { let mut a = a.borrow_mut(); *a.get_mut(index).ok_or_else(|| RuntimeError::new("نمایهٔ آرایه بیرون از محدوده است"))? = value; }
                            _ => return Err(RuntimeError::new("فقط خانه‌های آرایه قابل تغییر هستند")),
                        }
                    }
                }
            }
            match block.terminator.as_ref().ok_or_else(|| RuntimeError::new("بلوک بدون پایان‌دهندهٔ کنترل جریان"))? {
                Terminator::Return(id) => return id.map(|id| get(&values, id).map(|value| self.copy_value(value))).transpose().map(|v| v.unwrap_or(Value::Null)),
                Terminator::Jump(target) => block_id = *target,
                Terminator::Branch { condition, then_block, else_block } => block_id = if get(&values, *condition)?.boolean()? { *then_block } else { *else_block },
                Terminator::Unreachable => return Err(RuntimeError::new("اجرای مسیر غیرقابل‌دسترس IR")),
            }
        }
    }
}
fn get(values: &HashMap<ValueId, Value>, id: ValueId) -> Result<&Value, RuntimeError> {
    values.get(&id).ok_or_else(|| RuntimeError::new(format!("مقدار میانی %{id} تعریف نشده است")))
}
fn normalize_number(s: &str) -> String {
    s.chars().filter(|c| *c != '_').map(|c| match c {
        '۰'..='۹' => char::from_u32('0' as u32 + c as u32 - '۰' as u32).unwrap_or(c),
        '٠'..='٩' => char::from_u32('0' as u32 + c as u32 - '٠' as u32).unwrap_or(c),
        '٫' => '.', x => x,
    }).collect()
}
fn decode(s: &str, quote: char) -> Result<String, RuntimeError> {
    let body = s.strip_prefix(quote).and_then(|x| x.strip_suffix(quote))
        .ok_or_else(|| RuntimeError::new("رشته قالب معتبری ندارد"))?;
    let mut out = String::new();
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let escape = chars.next().ok_or_else(|| RuntimeError::new("دنبالهٔ گریز ناقص است"))?;
        match escape {
            'n' => out.push('\n'),
            'r' => out.push('\r'),
            't' => out.push('\t'),
            '0' => out.push('\0'),
            '\\' => out.push('\\'),
            '"' => out.push('"'),
            '\'' => out.push('\''),
            '{' => out.push('{'),
            '}' => out.push('}'),
            'u' => {
                if chars.next() != Some('{') {
                    return Err(RuntimeError::new("دنبالهٔ یونیکد باید به شکل \\\\u{...} باشد"));
                }
                let mut digits = String::new();
                loop {
                    match chars.next() {
                        Some('}') => break,
                        Some(c) if c.is_ascii_hexdigit() && digits.len() < 6 => digits.push(c),
                        _ => return Err(RuntimeError::new("کد یونیکد نامعتبر است")),
                    }
                }
                if digits.is_empty() {
                    return Err(RuntimeError::new("کد یونیکد نمی‌تواند تهی باشد"));
                }
                let scalar = u32::from_str_radix(&digits, 16)
                    .ok().and_then(char::from_u32)
                    .ok_or_else(|| RuntimeError::new("کد یونیکد نویسهٔ معتبری نیست"))?;
                out.push(scalar);
            }
            _ => return Err(RuntimeError::new("دنبالهٔ گریز ناشناخته است")),
        }
    }
    Ok(out)
}
fn parse_based_integer(value: &str) -> Option<i64> {
    let value = value.trim_end_matches(['l', 'L']);
    let (negative, unsigned) = value.strip_prefix('-').map_or((false, value), |rest| (true, rest));
    let (radix, digits) = if let Some(digits) = unsigned.strip_prefix("0x").or_else(|| unsigned.strip_prefix("0X")) {
        (16, digits)
    } else if let Some(digits) = unsigned.strip_prefix("0b").or_else(|| unsigned.strip_prefix("0B")) {
        (2, digits)
    } else if let Some(digits) = unsigned.strip_prefix("0o").or_else(|| unsigned.strip_prefix("0O")) {
        (8, digits)
    } else {
        return None;
    };
    let magnitude = u64::from_str_radix(digits, radix).ok()?;
    if negative {
        if magnitude == (1u64 << 63) { Some(i64::MIN) }
        else if magnitude <= i64::MAX as u64 { Some(-(magnitude as i64)) }
        else { None }
    } else if magnitude <= i64::MAX as u64 {
        Some(magnitude as i64)
    } else {
        None
    }
}

fn constant(c: &Constant) -> Result<Value, RuntimeError> {
    match c {
        Constant::Number(s) => {
            let s = normalize_number(s);
            if s.starts_with("0x") || s.starts_with("0X") || s.starts_with("0b") || s.starts_with("0B")
                || s.starts_with("0o") || s.starts_with("0O") || s.starts_with("-0x") || s.starts_with("-0X")
                || s.starts_with("-0b") || s.starts_with("-0B") || s.starts_with("-0o") || s.starts_with("-0O")
            {
                return parse_based_integer(&s).map(Value::Int)
                    .ok_or_else(|| RuntimeError::new("عدد صحیح مبنایی خارج از محدودهٔ پشتیبانی‌شده است"));
            }
            let suffix = s.chars().last();
            let n = s.trim_end_matches(['f','F','d','D','u','U','l','L']);
            match suffix {
                Some('f' | 'F') => n.parse::<f32>().map(Value::Float)
                    .map_err(|_| RuntimeError::new("عدد اعشاری تک‌دقت معتبر نیست")),
                Some('d' | 'D') => n.parse::<f64>().map(Value::Double)
                    .map_err(|_| RuntimeError::new("عدد اعشاری دودقت معتبر نیست")),
                _ if !n.contains('.') && !n.contains('e') && !n.contains('E') =>
                    n.parse::<i64>().map(Value::Int)
                        .map_err(|_| RuntimeError::new("عدد صحیح خارج از محدودهٔ پشتیبانی‌شده است")),
                _ => n.parse::<f32>().map(Value::Float)
                    .map_err(|_| RuntimeError::new("عدد اعشاری معتبر نیست")),
            }
        }
        Constant::String(s) => Ok(Value::String(decode(s, '"')?)),
        Constant::Character(s) => {
            let decoded = decode(s, '\'')?;
            let mut chars = decoded.chars();
            let c = chars.next().ok_or_else(|| RuntimeError::new("نویسه تهی است"))?;
            if chars.next().is_some() { return Err(RuntimeError::new("نویسه باید یک نویسه باشد")); }
            Ok(Value::Character(c))
        }
        Constant::Boolean(v) => Ok(Value::Bool(*v)), Constant::Null => Ok(Value::Null),
    }
}
fn compare_numeric(a: &Value, b: &Value) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering;
    fn int_float(integer: i64, float: f64) -> Option<Ordering> {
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
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => Some(x.cmp(y)),
        (Value::Float(x), Value::Float(y)) => x.partial_cmp(y),
        (Value::Double(x), Value::Double(y)) => x.partial_cmp(y),
        (Value::Float(x), Value::Double(y)) => (*x as f64).partial_cmp(y),
        (Value::Double(x), Value::Float(y)) => x.partial_cmp(&(*y as f64)),
        (Value::Int(x), Value::Float(y)) => int_float(*x, *y as f64),
        (Value::Float(x), Value::Int(y)) => int_float(*y, *x as f64).map(Ordering::reverse),
        (Value::Int(x), Value::Double(y)) => int_float(*x, *y),
        (Value::Double(x), Value::Int(y)) => int_float(*y, *x).map(Ordering::reverse),
        _ => None,
    }
}

fn binary(op: &str, a: Value, b: Value, struct_types: &HashSet<String>) -> Result<Value, RuntimeError> {
    if matches!(op, "<" | ">" | "<=" | ">=") {
        if let Some(ordering) = compare_numeric(&a, &b) {
            use std::cmp::Ordering;
            let result = match op {
                "<" => ordering == Ordering::Less,
                ">" => ordering == Ordering::Greater,
                "<=" => ordering != Ordering::Greater,
                ">=" => ordering != Ordering::Less,
                _ => unreachable!(),
            };
            return Ok(Value::Bool(result));
        }
        if matches!((&a, &b), (Value::Int(_) | Value::Float(_) | Value::Double(_), Value::Int(_) | Value::Float(_) | Value::Double(_))) {
            return Ok(Value::Bool(false));
        }
    }
    match op {
        "==" => return Ok(Value::Bool(a.equals(&b, struct_types))), "!=" => return Ok(Value::Bool(!a.equals(&b, struct_types))),
        "&&" => return Ok(Value::Bool(a.boolean()? && b.boolean()?)),
        "||" => return Ok(Value::Bool(a.boolean()? || b.boolean()?)),
        "+" if matches!((&a, &b), (Value::String(_), _) | (_, Value::String(_))) => return Ok(Value::String(format!("{}{}", a.display(), b.display()))),
        _ => {}
    }
    let (x, y) = (a.number()?, b.number()?);
    if matches!(op, "/" | "%") && y == 0.0 { return Err(RuntimeError::new("تقسیم بر صفر مجاز نیست")); }
    if let (Value::Int(i), Value::Int(j)) = (&a, &b) {
        let bitwise = match op {
            "&" => Some(*i & *j),
            "|" => Some(*i | *j),
            "^" => Some(*i ^ *j),
            "<<" => Some(i.wrapping_shl((*j as u32) & 63)),
            ">>" => Some(i.wrapping_shr((*j as u32) & 63)),
            _ => None,
        };
        if let Some(value) = bitwise { return Ok(Value::Int(value)); }
        let result = match op {
            "+" => i.checked_add(*j),
            "-" => i.checked_sub(*j),
            "*" => i.checked_mul(*j),
            "/" => i.checked_div(*j),
            "%" => i.checked_rem(*j),
            _ => None,
        };
        if matches!(op, "+" | "-" | "*" | "/" | "%") {
            return result.map(Value::Int).ok_or_else(|| {
                let operation = match op {
                    "+" => "جمع",
                    "-" => "تفریق",
                    "*" => "ضرب",
                    "/" => "تقسیم",
                    "%" => "باقی‌مانده‌گیری",
                    _ => unreachable!(),
                };
                RuntimeError::new(format!("سرریز در عملیات {operation} با عدد صحیح ۶۴ بیتی"))
            });
        }
    }
    if matches!(op, "&" | "|" | "^" | "<<" | ">>") {
        return Err(RuntimeError::new("عملگرهای بیتی و جابه‌جایی تنها به دو مقدار عدد صحیح نیاز دارند"));
    }
    let result = match op {
        "+" => x + y, "-" => x - y, "*" => x * y,
        "/" => x / y, "%" => x % y,
        _ => return Err(RuntimeError::new(format!("عملگر «{op}» پشتیبانی نمی‌شود"))),
    };
    if matches!(a, Value::Double(_)) || matches!(b, Value::Double(_)) {
        Ok(Value::Double(result))
    } else {
        Ok(Value::Float(result as f32))
    }
}

/// Executes a verified module. A zero-argument function named main or آغاز is required.
pub fn run(module: &IrModule) -> Result<String, RuntimeError> {
    let entries: Vec<_> = module.functions.iter().filter(|f| {
        let short_name = f.name.rsplit("::").next().unwrap_or(&f.name);
        matches!(short_name, "main" | "Main" | "آغاز") && f.parameters.is_empty()
    }).collect();
    if entries.len() != 1 {
        return Err(RuntimeError::new("برنامه باید دقیقاً یک تابع یا روش بدون ورودی با نام main، Main یا آغاز داشته باشد"));
    }
    let mut vm = Interpreter::new(module);
    vm.invoke(entries[0], Vec::new(), None)?;
    Ok(vm.output)
}

#[cfg(test)]
mod tests {
    use crate::{ir, ir_verify, lexer::lex, parser::Parser};
    use super::run;
    fn execute(source: &str) -> Result<String, String> {
        let program = Parser::new(lex(source).map_err(|e| e.message)?).parse_program().map_err(|e| e.message)?;
        let module = ir::lower(&program);
        ir_verify::verify(&module).map_err(|e| e.message)?;
        run(&module).map_err(|e| e.message)
    }
    #[test]
    fn reports_signed_integer_addition_overflow() {
        let source = "تهی آغاز() { عدد مقدار = ۹۲۲۳۳۷۲۰۳۶۸۵۴۷۷۵۸۰۰ + ۷؛ چاپ(مقدار + ۱)؛ }";
        let error = execute(source).unwrap_err();
        assert!(error.contains("سرریز در عملیات جمع"), "{error}");
    }

    #[test]
    fn reports_signed_integer_subtraction_overflow() {
        let source = "تهی آغاز() { عدد کمینه = -۹۲۲۳۳۷۲۰۳۶۸۵۴۷۷۵۸۰۷ - ۱؛ چاپ(کمینه - ۱)؛ }";
        let error = execute(source).unwrap_err();
        assert!(error.contains("سرریز در عملیات تفریق"), "{error}");
    }

    #[test]
    fn reports_signed_integer_multiplication_overflow() {
        let source = "تهی آغاز() { عدد بیشینه = ۹۲۲۳۳۷۲۰۳۶۸۵۴۷۷۵۸۰۷؛ چاپ(بیشینه * ۲)؛ }";
        let error = execute(source).unwrap_err();
        assert!(error.contains("سرریز در عملیات ضرب"), "{error}");
    }

    #[test]
    fn reports_signed_integer_negation_overflow() {
        let source = "تهی آغاز() { عدد کمینه = -۹۲۲۳۳۷۲۰۳۶۸۵۴۷۷۵۸۰۷ - ۱؛ چاپ(-کمینه)؛ }";
        let error = execute(source).unwrap_err();
        assert!(error.contains("سرریز عدد صحیح"), "{error}");
    }

    #[test]
    fn reports_signed_integer_division_overflow() {
        let source = "تهی آغاز() { عدد کمینه = -۹۲۲۳۳۷۲۰۳۶۸۵۴۷۷۵۸۰۷ - ۱؛ چاپ(کمینه / -۱)؛ }";
        let error = execute(source).unwrap_err();
        assert!(error.contains("سرریز در عملیات تقسیم"), "{error}");
    }

    #[test]
    fn reports_signed_integer_remainder_overflow() {
        let source = "تهی آغاز() { عدد کمینه = -۹۲۲۳۳۷۲۰۳۶۸۵۴۷۷۵۸۰۷ - ۱؛ چاپ(کمینه % -۱)؛ }";
        let error = execute(source).unwrap_err();
        assert!(error.contains("سرریز در عملیات باقی‌مانده‌گیری"), "{error}");
    }

    #[test]
    fn dispatches_interface_calls_to_the_concrete_implementing_type() {
        let source = "پیمان حرکت { عدد سرعت()؛ } رده بازیکن : حرکت { عدد سرعت() { بازگردان ۴۲؛ } } تهی آغاز() { حرکت مورد = نو بازیکن()؛ چاپ(مورد.سرعت())؛ }";
        assert_eq!(execute(source).unwrap(), "42\n");
    }

    #[test]
    fn dispatches_multiple_interface_calls_on_a_class_with_a_base_class() {
        let source = "پیمان خواندنی { عدد بخوان()؛ } پیمان نوشتنی { تهی بنویس(عدد مقدار)؛ } رده انبار { عدد مقدار() { بازگردان ۴۲؛ } } رده بافر : انبار پیاده‌سازی خواندنی، نوشتنی { عدد بخوان() { بازگردان مقدار()؛ } تهی بنویس(عدد مقدار) { چاپ(مقدار)؛ } } تهی آغاز() { خواندنی خواننده = نو بافر()؛ نوشتنی نویسنده = نو بافر()؛ چاپ(خواننده.بخوان())؛ نویسنده.بنویس(۷)؛ }";
        assert_eq!(execute(source).unwrap(), "42\n7\n");
    }

    #[test]
    fn dispatches_inherited_interface_implementation_on_derived_instance() {
        let source = "پیمان شناسه { عدد دریافت()؛ } رده پایه پیاده‌سازی شناسه { عدد دریافت() { بازگردان ۴۲؛ } } رده فرزند : پایه {} تهی آغاز() { شناسه مورد = نو فرزند()؛ چاپ(مورد.دریافت())؛ }";
        assert_eq!(execute(source).unwrap(), "42\n");
    }

    #[test]
    fn reads_and_writes_interface_properties_on_concrete_objects() {
        let source = "پیمان مقدار { عدد ارزش { دریافت؛ گماردن؛ } } رده داده پیاده‌سازی مقدار { عدد ارزش { دریافت؛ گماردن؛ } } تهی آغاز() { مقدار مورد = نو داده()؛ مورد.ارزش = ۴۲؛ چاپ(مورد.ارزش)؛ }";
        assert_eq!(execute(source).unwrap(), "42\n");
    }

    #[test]
    fn dispatches_methods_inherited_through_interface_contracts() {
        let source = "پیمان پایه { عدد مقدار()؛ } پیمان گسترش‌یافته : پایه { عدد دیگر()؛ } رده ابزار : گسترش‌یافته { عدد مقدار() { بازگردان ۲۰؛ } عدد دیگر() { بازگردان ۲۲؛ } } تهی آغاز() { پایه مورد = نو ابزار()؛ چاپ(مورد.مقدار())؛ }";
        assert_eq!(execute(source).unwrap(), "20\n");
    }

    #[test]
    fn dispatches_interface_methods_on_struct_values() {
        let source = "پیمان خواندنی { عدد بخوان()؛ } ساختار بافر پیاده‌سازی خواندنی { عدد بخوان() { بازگردان ۴۲؛ } } تهی آغاز() { خواندنی مورد = نو بافر()؛ چاپ(مورد.بخوان())؛ }";
        assert_eq!(execute(source).unwrap(), "42\n");
    }

    #[test]
    fn default_nested_struct_values_are_independent() {
        let source = "ساختار نقطه { عدد x؛ } ساختار قاب { نقطه درون؛ } تهی آغاز() { قاب الف = نو قاب()؛ قاب ب = الف؛ ب.درون.x = ۷؛ چاپ(الف.درون.x)؛ چاپ(ب.درون.x)؛ }";
        assert_eq!(execute(source).unwrap(), "0\n7\n");
    }

    #[test]
    fn struct_assignment_copies_value_instead_of_aliasing() {
        let source = "ساختار نقطه { عدد x؛ } تهی آغاز() { نقطه الف = نو نقطه()؛ الف.x = ۱؛ نقطه ب = الف؛ ب.x = ۲؛ چاپ(الف.x)؛ چاپ(ب.x)؛ }";
        assert_eq!(execute(source).unwrap(), "1\n2\n");
    }

    #[test]
    fn struct_equality_compares_values_while_class_equality_compares_identity() {
        let source = "ساختار نقطه { عدد x؛ } رده شیء { عدد x؛ } تهی آغاز() { نقطه الف = نو نقطه()؛ الف.x = ۴؛ نقطه ب = الف؛ شیء اول = نو شیء()؛ شیء دوم = نو شیء()؛ چاپ(الف == ب)؛ چاپ(اول == دوم)؛ }";
        assert_eq!(execute(source).unwrap(), "درست\nنادرست\n");
    }

    #[test]
    fn struct_arguments_are_passed_by_value() {
        let source = "ساختار نقطه { عدد x؛ } تهی تغییر(نقطه مقدار) { مقدار.x = ۹؛ } تهی آغاز() { نقطه الف = نو نقطه()؛ الف.x = ۱؛ تغییر(الف)؛ چاپ(الف.x)؛ }";
        assert_eq!(execute(source).unwrap(), "1\n");
    }

    #[test]
    fn struct_return_values_are_copied() {
        let source = "ساختار نقطه { عدد x؛ } نقطه کپی(نقطه مقدار) { بازگردان مقدار؛ } تهی آغاز() { نقطه الف = نو نقطه()؛ الف.x = ۱؛ نقطه ب = کپی(الف)؛ ب.x = ۲؛ چاپ(الف.x)؛ چاپ(ب.x)؛ }";
        assert_eq!(execute(source).unwrap(), "1\n2\n");
    }

    #[test]
    fn nested_struct_fields_are_copied_recursively() {
        let source = "ساختار نقطه { عدد x؛ } ساختار قاب { نقطه درون؛ } تهی آغاز() { نقطه الف = نو نقطه()؛ الف.x = ۱؛ قاب اول = نو قاب()؛ اول.درون = الف؛ قاب دوم = اول؛ دوم.درون.x = ۲؛ چاپ(اول.درون.x)؛ چاپ(دوم.درون.x)؛ }";
        assert_eq!(execute(source).unwrap(), "1\n2\n");
    }

    #[test]
    fn struct_array_elements_are_copied_on_insert_and_read() {
        let source = "ساختار نقطه { عدد x؛ } تهی آغاز() { نقطه الف = نو نقطه()؛ الف.x = ۱؛ نقطه[] داده = [الف]؛ نقطه ب = داده[۰]؛ ب.x = ۲؛ چاپ(داده[۰].x)؛ چاپ(ب.x)؛ }";
        assert_eq!(execute(source).unwrap(), "1\n2\n");
    }

    #[test]
    fn class_assignment_preserves_reference_identity() {
        let source = "رده شیء { عدد x؛ } تهی آغاز() { شیء الف = نو شیء()؛ الف.x = ۱؛ شیء ب = الف؛ ب.x = ۲؛ چاپ(الف.x)؛ }";
        assert_eq!(execute(source).unwrap(), "2\n");
    }

    #[test]
    fn array_assignment_preserves_reference_identity() {
        let source = "تهی آغاز() { عدد[] الف = [۱]؛ عدد[] ب = الف؛ ب[۰] = ۲؛ چاپ(الف[۰])؛ }";
        assert_eq!(execute(source).unwrap(), "2\n");
    }

    #[test] fn runs_persian_entry_and_unicode_output() {
        assert_eq!(execute("تهی آغاز() { چاپ(\"درود رافوک\"); }").unwrap(), "درود رافوک\n");
    }
    #[test] fn runs_class_entry_point() {
        let s = "رده برنامه { ایستا تهی آغاز() { چاپ(\"سلام\")؛ } }";
        assert_eq!(execute(s).unwrap(), "سلام\n");
    }
    #[test] fn runs_function_calls_and_arithmetic() {
        let s = "عدد جمع(عدد الف، عدد ب) { بازگردان الف + ب؛ } تهی آغاز() { چاپ(جمع(۲۰، ۲۲)); }";
        assert_eq!(execute(s).unwrap(), "42\n");
    }
    #[test] fn evaluates_interpolated_strings_and_embedded_expressions() {
        let s = "تهی آغاز() { رشته نام = \"رافوک\"؛ عدد امتیاز = ۴۱؛ چاپ($\"Score: {امتیاز + ۱} / {نام}\")؛ }";
        assert_eq!(execute(s).unwrap(), "Score: 42 / رافوک\n");
    }
    #[test] fn supports_escaped_braces_in_interpolated_strings() {
        let s = "تهی آغاز() { چاپ($\"Literal {{braces}}: {۴۲}\")؛ }";
        assert_eq!(execute(s).unwrap(), "Literal {braces}: 42\n");
    }
    #[test] fn floating_suffixes_preserve_floating_point_runtime_values() {
        let s = "تهی آغاز() { چاپ(5f / 2f)؛ چاپ(5d / 2d)؛ چاپ(5F / 2D)؛ }";
        assert_eq!(execute(s).unwrap(), "2.5\n2.5\n2.5\n");
    }
    #[test] fn float_and_double_use_distinct_runtime_precision() {
        let s = "تهی آغاز() { چاپ(16777217f)؛ چاپ(16777217d)؛ چاپ(16777217f + 0f)؛ چاپ(16777217d + 0d)؛ }";
        assert_eq!(execute(s).unwrap(), "16777216\n16777217\n16777216\n16777217\n");
    }
    #[test] fn integer_suffixes_remain_integer_literals() {
        let s = "تهی آغاز() { چاپ(12L / 2L)؛ }";
        assert_eq!(execute(s).unwrap(), "6\n");
    }
    #[test] fn runs_branches_and_loops() {
        let s = "تهی آغاز() { عدد شمار = ۰؛ تاوقتی (شمار < ۳) { چاپ(شمار)؛ شمار += ۱؛ } اگر (شمار == ۳) { چاپ(\"تمام\"); } }";
        assert_eq!(execute(s).unwrap(), "0\n1\n2\nتمام\n");
    }
    #[test] fn runs_arrays_and_mutation() {
        let s = "تهی آغاز() { عدد[] داده = [۱، ۲]؛ داده[۱] = ۹؛ چاپ(داده[۰] + داده[۱])؛ }";
        assert_eq!(execute(s).unwrap(), "10\n");
    }
    #[test] fn initializes_default_and_explicit_fields() {
        let s = "رده بازیکن { عدد جان = ۱۰۰؛ درست‌نما زنده؛ عدد دریافت() { بازگردان جان؛ } } تهی آغاز() { بازیکن مورد = نو بازیکن()؛ چاپ(مورد.دریافت())؛ }";
        assert_eq!(run(&{
            let program = Parser::new(lex(s).unwrap()).parse_program().unwrap();
            ir::lower(&program)
        }).unwrap(), "100\n");
    }
    #[test] fn runs_constructor_and_instance_method() {
        let s = "رده شمارنده { عدد مقدار؛ شمارنده(عدد آغازین) { این.مقدار = آغازین؛ } عدد دریافت() { بازگردان این.مقدار؛ } } تهی آغاز() { شمارنده مورد = نو شمارنده(۴۲)؛ چاپ(مورد.دریافت())؛ }";
        assert_eq!(execute(s).unwrap(), "42\n");
    }
    #[test] fn executes_inherited_methods_and_initializes_inherited_fields() {
        let s = "رده پایه { عدد جان = ۷۵؛ عدد دریافت() { بازگردان این.جان؛ } } رده فرزند : پایه {} تهی آغاز() { فرزند مورد = نو فرزند()؛ چاپ(مورد.دریافت())؛ }";
        assert_eq!(execute(s).unwrap(), "75\n");
    }
    #[test] fn resolves_unqualified_instance_method_calls_on_current_receiver() {
        let s = "رده شمارنده { عدد یکی() { بازگردان ۱؛ } عدد دریافت() { بازگردان یکی() + ۴۱؛ } } تهی آغاز() { شمارنده مورد = نو شمارنده()؛ چاپ(مورد.دریافت())؛ }";
        assert_eq!(execute(s).unwrap(), "42\n");
    }
    #[test] fn resolves_unqualified_inherited_method_calls_on_derived_receiver() {
        let s = "رده پایه { عدد یکی() { بازگردان ۱؛ } } رده فرزند : پایه { عدد دریافت() { بازگردان یکی() + ۴۱؛ } } تهی آغاز() { فرزند مورد = نو فرزند()؛ چاپ(مورد.دریافت())؛ }";
        assert_eq!(execute(s).unwrap(), "42\n");
    }
    #[test] fn derived_methods_override_inherited_runtime_dispatch() {
        let s = "رده پایه { عدد دریافت() { بازگردان ۱؛ } } رده فرزند : پایه { عدد دریافت() { بازگردان ۲؛ } } تهی آغاز() { فرزند مورد = نو فرزند()؛ چاپ(مورد.دریافت())؛ }";
        assert_eq!(execute(s).unwrap(), "2\n");
    }
    #[test] fn inherited_fields_are_initialized_before_child_constructor_body() {
        let s = "رده پایه { عدد جان = ۷۵؛ } رده فرزند : پایه { فرزند() { این.جان += ۲۵؛ } عدد دریافت() { بازگردان این.جان؛ } } تهی آغاز() { فرزند مورد = نو فرزند()؛ چاپ(مورد.دریافت())؛ }";
        assert_eq!(execute(s).unwrap(), "100\n");
    }
    #[test] fn invokes_parameterless_base_constructor_before_derived_constructor() {
        let s = "رده پایه { عدد جان؛ پایه() { این.جان = ۵۰؛ } } رده فرزند : پایه { فرزند() { این.جان += ۲۵؛ } عدد دریافت() { بازگردان این.جان؛ } } تهی آغاز() { فرزند مورد = نو فرزند()؛ چاپ(مورد.دریافت())؛ }";
        assert_eq!(execute(s).unwrap(), "75\n");
    }
    #[test] fn preserves_short_circuit_evaluation() {
        let s = "درست‌نما جانبی() { چاپ(\"نباید چاپ شود\")؛ بازگردان درست؛ } تهی آغاز() { درست‌نما الف = نادرست && جانبی()؛ درست‌نما ب = درست || جانبی()؛ چاپ(\"درست\")؛ }";
        assert_eq!(execute(s).unwrap(), "درست\n");
    }
    #[test] fn user_defined_print_function_overrides_builtin() {
        let s = "تهی Print(عدد مقدار) { چاپ(مقدار + ۱)؛ } تهی آغاز() { Print(۲)؛ }";
        assert_eq!(execute(s).unwrap(), "3\n");
    }
    #[test] fn dispatches_overloads_using_runtime_argument_types() {
        let s = "عدد گزینش(عدد مقدار) { بازگردان ۱؛ } عدد گزینش(رشته مقدار) { بازگردان ۲؛ } تهی آغاز() { چاپ(گزینش(۷))؛ چاپ(گزینش(\"هفت\"))؛ }";
        assert_eq!(execute(s).unwrap(), "1\n2\n");
    }
    #[test] fn prefers_exact_overloads_before_numeric_widening() {
        let s = "عدد گزینش(اعشاری مقدار) { بازگردان ۱؛ } عدد گزینش(دوریز مقدار) { بازگردان ۲؛ } تهی آغاز() { چاپ(گزینش(۷))؛ }";
        assert_eq!(execute(s).unwrap(), "1\n");
    }
    #[test] fn dispatches_method_overloads() {
        let s = "رده مبدل { عدد تبدیل(عدد مقدار) { بازگردان ۱؛ } عدد تبدیل(رشته مقدار) { بازگردان ۲؛ } } تهی آغاز() { مبدل ابزار = نو مبدل()؛ چاپ(ابزار.تبدیل(۵))؛ چاپ(ابزار.تبدیل(\"پنج\"))؛ }";
        assert_eq!(execute(s).unwrap(), "1\n2\n");
    }
    #[test] fn dispatches_constructor_overloads() {
        let s = "رده جعبه { عدد مقدار؛ جعبه(عدد ورودی) { مقدار = ۱؛ } جعبه(رشته ورودی) { مقدار = ۲؛ } عدد دریافت() { بازگردان مقدار؛ } } تهی آغاز() { جعبه الف = نو جعبه(۵)؛ جعبه ب = نو جعبه(\"پنج\")؛ چاپ(الف.دریافت())؛ چاپ(ب.دریافت())؛ }";
        assert_eq!(execute(s).unwrap(), "1\n2\n");
    }
    #[test] fn supports_recursive_function_calls() {
        let s = "عدد فاکتوریل(عدد مقدار) { اگر (مقدار <= ۱) { بازگردان ۱؛ } بازگردان مقدار * فاکتوریل(مقدار - ۱)؛ } تهی آغاز() { چاپ(فاکتوریل(۶))؛ }";
        assert_eq!(execute(s).unwrap(), "720\n");
    }
    #[test] fn executes_auto_property_storage() {
        let s = "رده بازیکن { عدد جان { دریافت؛ گماردن؛ } بازیکن(عدد آغازین) { جان = آغازین؛ } عدد دریافت_جان() { بازگردان جان؛ } } تهی آغاز() { بازیکن مورد = نو بازیکن(۴۲)؛ چاپ(مورد.دریافت_جان())؛ }";
        assert_eq!(execute(s).unwrap(), "42\n");
    }
    #[test] fn preserves_lexical_shadowing_and_unqualified_field_access() {
        let s = "رده شمارنده { عدد مقدار = ۱؛ شمارنده() { مقدار = ۴۲؛ } عدد دریافت() { بازگردان مقدار؛ } } تهی آغاز() { عدد بیرونی = ۹؛ { عدد بیرونی = ۲؛ چاپ(بیرونی)؛ } چاپ(بیرونی)؛ شمارنده مورد = نو شمارنده()؛ چاپ(مورد.دریافت())؛ }";
        assert_eq!(execute(s).unwrap(), "2\n9\n42\n");
    }
    #[test] fn indexes_unicode_strings_by_character() {
        let s = "تهی آغاز() { رشته پیام = \"سلام\"؛ چاپ(پیام[۰])؛ }";
        assert_eq!(execute(s).unwrap(), "س\n");
    }
    #[test] fn concatenates_strings_and_characters() {
        let s = "تهی آغاز() { رشته پیام = \"رافوک\"؛ پیام += \"!\"؛ چاپ(پیام)؛ }";
        assert_eq!(execute(s).unwrap(), "رافوک!\n");
    }
    #[test] fn decodes_unicode_scalar_escapes_in_strings_and_characters() {
        let s = r#"تهی آغاز() { چاپ("\u{1F600}")؛ چاپ('\u{6D4}')؛ }"#;
        assert_eq!(execute(s).unwrap(), "😀\n۔\n");
    }
    #[test] fn rejects_invalid_unicode_scalar_escapes() {
        assert!(execute(r#"تهی آغاز() { چاپ("\u{D800}")؛ }"#).unwrap_err().contains("یونیکد"));
        assert!(execute(r#"تهی آغاز() { چاپ("\u{}")؛ }"#).unwrap_err().contains("یونیکد"));
    }
    #[test] fn supports_minimum_signed_64_bit_integer_literal() {
        let source = "تهی آغاز() { چاپ(-۹۲۲۳۳۷۲۰۳۶۸۵۴۷۷۵۸۰۸)؛ }";
        assert_eq!(execute(source).unwrap(), "-9223372036854775808\n");
    }
    #[test] fn rejects_positive_integer_literal_above_i64_maximum() {
        let source = "تهی آغاز() { چاپ(۹۲۲۳۳۷۲۰۳۶۸۵۴۷۷۵۸۰۸)؛ }";
        assert!(execute(source).unwrap_err().contains("محدوده"));
    }
    #[test] fn rejects_division_by_zero() {
        assert!(execute("تهی آغاز() { چاپ(۱ / ۰)؛ }").unwrap_err().contains("صفر"));
    }
    #[test] fn stops_infinite_loops() {
        assert!(execute("تهی آغاز() { تاوقتی (درست) {} }").unwrap_err().contains("گام"));
    }
    #[test] fn compares_large_integers_without_float_precision_loss() {
        let s = "تهی آغاز() { چاپ(۹۰۰۷۱۹۹۲۵۴۷۴۰۹۹۳ > ۹۰۰۷۱۹۹۲۵۴۷۴۰۹۹۲)؛ چاپ(۹۰۰۷۱۹۹۲۵۴۷۴۰۹۹۲ < ۹۰۰۷۱۹۹۲۵۴۷۴۰۹۹۳)؛ }";
        assert_eq!(execute(s).unwrap(), "درست\nدرست\n");
    }
    #[test] fn compares_mixed_numeric_values_without_rounding_integers() {
        let s = "تهی آغاز() { چاپ(۹۰۰۷۱۹۹۲۵۴۷۴۰۹۹۳ > ۹۰۰۷۱۹۹۲۵۴۷۴۰۹۹۲٫۰)؛ چاپ(۹۰۰۷۱۹۹۲۵۴۷۴۰۹۹۲ < ۹۰۰۷۱۹۹۲۵۴۷۴۰۹۹۳٫۰)؛ چاپ(۱ < ۱٫۵)؛ چاپ(۱٫۵ > ۱)؛ }";
        assert_eq!(execute(s).unwrap(), "درست\nنادرست\nدرست\nدرست\n");
    }
    #[test] fn compares_mixed_integer_and_float_values_exactly() {
        let s = "تهی آغاز() { چاپ(۱ == ۱٫۰)؛ چاپ(۹۰۰۷۱۹۹۲۵۴۷۴۰۹۹۳ == ۹۰۰۷۱۹۹۲۵۴۷۴۰۹۹۲٫۰)؛ چاپ(۹۲۲۳۳۷۲۰۳۶۸۵۴۷۷۵۸۰۷ == ۹۲۲۳۳۷۲۰۳۶۸۵۴۷۷۵۸۰۸٫۰)؛ }";
        assert_eq!(execute(s).unwrap(), "درست\nنادرست\nنادرست\n");
    }
    #[test]
    fn executes_class_qualified_static_method_calls() {
        let source = "رده ابزار { ایستا عدد جمع(عدد الف، عدد ب) { بازگردان الف + ب؛ } } تهی آغاز() { چاپ(ابزار.جمع(۱۹، ۲۳))؛ }";
        assert_eq!(execute(source).unwrap(), "42\n");
    }

    #[test]
    fn executes_unqualified_static_calls_from_static_methods() {
        let source = "رده ابزار { ایستا عدد پایه() { بازگردان ۴۰؛ } ایستا عدد پاسخ() { بازگردان پایه() + ۲؛ } } تهی آغاز() { چاپ(ابزار.پاسخ())؛ }";
        assert_eq!(execute(source).unwrap(), "42\n");
    }

    #[test]
    fn executes_remainder_assignment() {
        let source = "تهی آغاز() { عدد مقدار = ۱۷؛ مقدار %= ۵؛ چاپ(مقدار)؛ مقدار %= ۲؛ چاپ(مقدار)؛ }";
        assert_eq!(execute(source).unwrap(), "2\n0\n");
    }

    #[test]
    fn rejects_remainder_assignment_by_zero() {
        let source = "تهی آغاز() { عدد مقدار = ۱۷؛ مقدار %= ۰؛ }";
        assert!(execute(source).unwrap_err().contains("صفر"));
    }

    #[test]
    fn executes_prefix_and_postfix_increment_and_decrement() {
        let source = "تهی آغاز() { عدد مقدار = ۵؛ چاپ(مقدار++)؛ چاپ(مقدار)؛ چاپ(++مقدار)؛ چاپ(مقدار--)؛ چاپ(--مقدار)؛ چاپ(مقدار)؛ }";
        assert_eq!(execute(source).unwrap(), "5\n6\n7\n7\n5\n5\n");
    }

    #[test]
    fn increments_array_elements_and_object_fields() {
        let source = "رده شمارنده { عدد مقدار؛ } تهی آغاز() { عدد[] داده = [۴]؛ داده[۰]++؛ شمارنده مورد = نو شمارنده()؛ ++مورد.مقدار؛ چاپ(داده[۰])؛ چاپ(مورد.مقدار)؛ }";
        assert_eq!(execute(source).unwrap(), "5\n1\n");
    }

    #[test]
    fn executes_only_the_selected_conditional_expression_branch() {
        let source = "تهی آغاز() { چاپ(درست؟ ۷ : ۱ / ۰)؛ چاپ(نادرست؟ ۱ / ۰ : ۹)؛ چاپ(درست؟ ۱۱ : نادرست؟ ۱ / ۰ : ۱۳)؛ }";
        assert_eq!(execute(source).unwrap(), "7\n9\n11\n");
    }

    #[test]
    fn conditional_expression_preserves_selected_value_types() {
        let source = "تهی آغاز() { چاپ(درست؟ 2.5 : ۱)؛ چاپ(نادرست؟ \"بله\" : \"خیر\")؛ }";
        assert_eq!(execute(source).unwrap(), "2.5\nخیر\n");
    }

    #[test]
    fn executes_do_while_body_at_least_once() {
        let source = "تهی آغاز() { عدد شمار = ۰؛ انجام { شمار++؛ } تاوقتی (نادرست)؛ چاپ(شمار)؛ }";
        assert_eq!(execute(source).unwrap(), "1\n");
    }

    #[test]
    fn executes_do_while_continue_and_break() {
        let source = "تهی آغاز() { عدد شمار = ۰؛ عدد مجموع = ۰؛ انجام { شمار++؛ اگر (شمار == ۲) ادامه؛ مجموع += شمار؛ اگر (شمار == ۴) بشکن؛ } تاوقتی (شمار < ۱۰)؛ چاپ(مجموع)؛ چاپ(شمار)؛ }";
        assert_eq!(execute(source).unwrap(), "8\n4\n");
    }

    #[test]
    fn executes_bitwise_operations_and_signed_shifts() {
        let source = "تهی آغاز() { چاپ(۵ & ۳)؛ چاپ(۵ | ۲)؛ چاپ(۵ ^ ۳)؛ چاپ(۱ << ۴)؛ چاپ(-۱۶ >> ۲)؛ چاپ(~۰)؛ چاپ(~۱ & ۳ | ۴ ^ ۲ << ۱)؛ }";
        assert_eq!(execute(source).unwrap(), "1\n7\n6\n16\n-4\n-1\n2\n");
    }

    #[test]
    fn executes_binary_octal_and_hexadecimal_integer_literals() {
        let source = "تهی آغاز() { چاپ(0b۱۰۱۰)؛ چاپ(0o۱۷)؛ چاپ(0xFF)؛ چاپ(0x7fff_ffff_ffff_ffff)؛ چاپ(-0x8000_0000_0000_0000)؛ چاپ(0xFF & 0b1010)؛ }";
        assert_eq!(execute(source).unwrap(), "10\n15\n255\n9223372036854775807\n-9223372036854775808\n10\n");
    }

    #[test]
    fn rejects_based_integer_literals_outside_signed_range() {
        let source = "تهی آغاز() { چاپ(0x8000_0000_0000_0000)؛ }";
        assert!(execute(source).unwrap_err().contains("مبنایی"));
    }

    #[test]
    fn executes_bitwise_compound_assignments() {
        let source = "تهی آغاز() { عدد مقدار = ۷؛ مقدار &= ۳؛ مقدار |= ۸؛ مقدار ^= ۱؛ مقدار <<= ۱؛ مقدار >>= ۲؛ چاپ(مقدار)؛ }";
        assert_eq!(execute(source).unwrap(), "5\n");
    }

}
