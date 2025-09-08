use std::cmp::Ordering;
use std::ops::{Div, Rem};
use std::sync::LazyLock;

use crate::{
    assembler::Operand, 
    interpreter::Interpreter, 
    instruction::{Instruction, InstructionTable}
};


macro_rules! arithmetic_instruction {
    ($interpreter:expr; $arguments:expr; $symbolic_op:tt; $unsigned_op: tt) => {{
        let (lhs, rhs) = pop!(2; $interpreter; $arguments);

        match (lhs, rhs) {
            (Operand::F32(m), Operand::F32(n)) =>$interpreter.push(Operand::F32(m $symbolic_op n)),
            (Operand::F64(m), Operand::F64(n)) => $interpreter.push(Operand::F64(m $symbolic_op n)),
            (Operand::I8(m), Operand::I8(n)) => $interpreter.push(Operand::I8(m $symbolic_op n)),
            (Operand::I16(m), Operand::I16(n)) => $interpreter.push(Operand::I16(m $symbolic_op n)),
            (Operand::I32(m), Operand::I32(n)) => $interpreter.push(Operand::I32(m $symbolic_op n)),
            (Operand::I64(m), Operand::I64(n)) => $interpreter.push(Operand::I64(m $symbolic_op n)),
            (Operand::U8(m), Operand::U8(n)) => 
                $interpreter.push(Operand::U8(m.$unsigned_op(n))),
            (Operand::U16(m), Operand::U16(n)) => 
                $interpreter.push(Operand::U16(m.$unsigned_op(n))),
            (Operand::U32(m), Operand::U32(n)) => 
                $interpreter.push(Operand::U32(m.$unsigned_op(n))),
            (Operand::U64(m), Operand::U64(n)) => 
                $interpreter.push(Operand::U64(m.$unsigned_op(n))),
            _ => panic!("expected numeric operands")
        }
    }}
}

macro_rules! bitwise_instruction {
    ($interpreter:expr; $arguments:expr; $op:tt; $bool_op:tt) => {{
       let (lhs, rhs) = pop!(2; $interpreter; $arguments);

        match (lhs, rhs) {
            (Operand::Boolean(m), Operand::Boolean(n)) =>
                $interpreter.push(Operand::Boolean(m $bool_op n)),
            (Operand::I8(m), Operand::I8(n)) => $interpreter.push(Operand::I8(m $op n)),
            (Operand::I16(m), Operand::I16(n)) => $interpreter.push(Operand::I16(m $op n)),
            (Operand::I32(m), Operand::I32(n)) => $interpreter.push(Operand::I32(m $op n)),
            (Operand::I64(m), Operand::I64(n)) => $interpreter.push(Operand::I64(m $op n)),
            (Operand::U8(m), Operand::U8(n)) => $interpreter.push(Operand::U8(m $op n)),
            (Operand::U16(m), Operand::U16(n)) => $interpreter.push(Operand::U16(m $op n)),
            (Operand::U32(m), Operand::U32(n)) => $interpreter.push(Operand::U32(m $op n)),
            (Operand::U64(m), Operand::U64(n)) => $interpreter.push(Operand::U64(m $op n)),
            _ => panic!("expected integral operands")
        } 
    }};
    (invert; $interpreter:expr; $arguments:expr; $op:tt; $bool_op:tt) => {{
       let (lhs, rhs) = pop!(2; $interpreter; $arguments);

        match (lhs, rhs) { 
           (Operand::Boolean(m), Operand::Boolean(n)) =>
               $interpreter.push(Operand::Boolean(!(m $bool_op n))),
           (Operand::I8(m), Operand::I8(n)) => $interpreter.push(Operand::I8(!(m $op n))),
           (Operand::I16(m), Operand::I16(n)) => $interpreter.push(Operand::I16(!(m $op n))),
           (Operand::I32(m), Operand::I32(n)) => $interpreter.push(Operand::I32(!(m $op n))),
           (Operand::I64(m), Operand::I64(n)) => $interpreter.push(Operand::I64(!(m $op n))),
           (Operand::U8(m), Operand::U8(n)) => $interpreter.push(Operand::U8(!(m $op n))),
           (Operand::U16(m), Operand::U16(n)) => $interpreter.push(Operand::U16(!(m $op n))),
           (Operand::U32(m), Operand::U32(n)) => $interpreter.push(Operand::U32(!(m $op n))),
           (Operand::U64(m), Operand::U64(n)) => $interpreter.push(Operand::U64(!(m $op n))),
           _ => panic!("expected integral operands")
        } 
    }};
    (op not; $interpreter:expr; $arguments:expr; $op:tt; $bool_op:tt) => {{
       let (lhs, rhs) = pop!(2; $interpreter; $arguments);

        match (lhs, rhs) {
           (Operand::Boolean(m), Operand::Boolean(n)) =>
                $interpreter.push(Operand::Boolean(m $bool_op !n)),
            (Operand::I8(m), Operand::I8(n)) => $interpreter.push(Operand::I8(m $op !n)),
            (Operand::I16(m), Operand::I16(n)) => $interpreter.push(Operand::I16(m $op !n)),
            (Operand::I32(m), Operand::I32(n)) => $interpreter.push(Operand::I32(m $op !n)),
            (Operand::I64(m), Operand::I64(n)) => $interpreter.push(Operand::I64(m $op !n)),
            (Operand::U8(m), Operand::U8(n)) => $interpreter.push(Operand::U8(m $op !n)),
            (Operand::U16(m), Operand::U16(n)) => $interpreter.push(Operand::U16(m $op !n)),
            (Operand::U32(m), Operand::U32(n)) => $interpreter.push(Operand::U32(m $op !n)),
            (Operand::U64(m), Operand::U64(n)) => $interpreter.push(Operand::U64(m $op !n)),
            _ => panic!("expected integral operands")
        } 
    }};
}

macro_rules! jump_instruction {
    ($interpreter:expr; $arguments:expr; $op:tt) => {{
        let label = $interpreter.get_data($arguments[0]).get_label();
        let instruction_arguments = &$arguments[1..];
        let (lhs, rhs) = pop!(2; $interpreter; instruction_arguments);
        let condition = logical_operation!(lhs; rhs; $op);
        
        if condition { $interpreter.jump(label); }
    }};
    (and one; $interpreter:expr; $arguments:expr; $value:tt) => {{
        let label = $interpreter.get_data($arguments[0]).get_label();
        let instruction_arguments = &$arguments[1..];
        let lhs = pop!(1; $interpreter; instruction_arguments);

        let condition =
            match lhs {
                Operand::Boolean(b) => (b as usize) == $value,
                Operand::I8(m) => (m & 1) == $value,
                Operand::I16(m) => (m & 1) == $value,
                Operand::I32(m) => (m & 1) == $value,
                Operand::I64(m) => (m & 1) == $value,
                Operand::U8(m) => (m & 1) == $value,
                Operand::U16(m) => (m & 1) == $value,
                Operand::U32(m) => (m & 1) == $value,
                Operand::U64(m) => (m & 1) == $value,
                _ => panic!("expected integral operand")
            };

        if condition { $interpreter.jump(label); }
    }};
    (zero; $interpreter:expr; $arguments:expr; $op:tt) => {{
        let label = $interpreter.get_data($arguments[0]).get_label();
        let instruction_arguments = &$arguments[1..];
        let lhs = pop!(1; $interpreter; instruction_arguments);

        let condition =
            match lhs {
                Operand::Boolean(b) => (b as usize) $op 0,
                Operand::F32(m) => m $op 0.0f32,
                Operand::F64(m) => m $op 0.0f64,
                Operand::I8(m) => m $op 0,
                Operand::I16(m) => m $op 0,
                Operand::I32(m) => m $op 0,
                Operand::I64(m) => m $op 0,
                Operand::U8(m) => m $op 0,
                Operand::U16(m) => m $op 0,
                Operand::U32(m) => m $op 0,
                Operand::U64(m) => m $op 0,
                _ => panic!("expected numeric operand")
            };

        if condition { $interpreter.jump(label); }
    }};
}

macro_rules! load_on_address {
    ($interpreter:expr; $op:expr) => {
        match $op {
            Operand::Address(index) => *$interpreter.load(*index),
            op => *op
        }
    };
}

macro_rules! logical_instruction {
    ($interpreter:expr; $arguments:expr; $op:tt) => {{
       let (lhs, rhs) = pop!(2; $interpreter; $arguments);
       
       $interpreter.push(Operand::Boolean(logical_operation!(lhs; rhs; $op)));
    }};
}

macro_rules! logical_operation {
    ($lhs:expr; $rhs:expr; $op:tt) => {
        match ($lhs, $rhs) {
            (Operand::Boolean(m), Operand::Boolean(n)) => m $op n,
            (Operand::F32(m), Operand::F32(n)) => m $op n,
            (Operand::F64(m), Operand::F64(n)) => m $op n,
            (Operand::I8(m), Operand::I8(n)) => m $op n,
            (Operand::I16(m), Operand::I16(n)) => m $op n,
            (Operand::I32(m), Operand::I32(n)) => m $op n,
            (Operand::I64(m), Operand::I64(n)) => m $op n,
            (Operand::U8(m), Operand::U8(n)) => m $op n,
            (Operand::U16(m), Operand::U16(n)) => m $op n,
            (Operand::U32(m), Operand::U32(n)) => m $op n,
            (Operand::U64(m), Operand::U64(n)) => m $op n,
            _ => panic!("expected numeric operands")
        } 
    };
}

macro_rules! pop {
    (1; $interpreter:expr; $arguments:expr) => {
        match $arguments.len() {
            0 => $interpreter.pop(),
            1 => load_on_address!($interpreter; $interpreter.get_data($arguments[0])),
            _ => panic!("too many arguments")
        }
    };
    (2; $interpreter:expr; $arguments:expr) => {
        match $arguments.len() {
            0 => {
                let rhs = $interpreter.pop();
                ($interpreter.pop(), rhs)
            },
            1 => (
                $interpreter.pop(), 
                load_on_address!($interpreter; $interpreter.get_data($arguments[0]))
            ),
            2 => (
                load_on_address!($interpreter; $interpreter.get_data($arguments[0])), 
                load_on_address!($interpreter; $interpreter.get_data($arguments[1]))
            ),
            _ => panic!("too many arguments")
        }
    };
    (3; $interpreter:expr; $arguments:expr) => {
        match $arguments.len() {
            0 => {
                let third = $interpreter.pop();
                let second = $interpreter.pop();
                ($interpreter.pop(), second, third)
            },
            1 => {
                let third = load_on_address!($interpreter; $interpreter.get_data($arguments[0]));
                let second = $interpreter.pop();
                
                ($interpreter.pop(), second, third)
            },
            2 => (
                $interpreter.pop(),
                load_on_address!($interpreter; $interpreter.get_data($arguments[0])), 
                load_on_address!($interpreter; $interpreter.get_data($arguments[1]))
            ),
            3 => (
                load_on_address!($interpreter; $interpreter.get_data($arguments[0])), 
                load_on_address!($interpreter; $interpreter.get_data($arguments[1])),
                load_on_address!($interpreter; $interpreter.get_data($arguments[2]))
            ),
            _ => panic!("too many arguments")
        }
    };
}

fn add(interpreter: &mut Interpreter, args: &[usize]) { 
    arithmetic_instruction!(interpreter; args; +; wrapping_add) 
}

fn and(interpreter: &mut Interpreter, args: &[usize]) { 
    bitwise_instruction!(interpreter; args; &; &&)
}

fn andn(interpreter: &mut Interpreter, args: &[usize]) {
    bitwise_instruction!(op not; interpreter; args; &; &&)
}

fn begin(interpreter: &mut Interpreter, args: &[usize]) {
    interpreter.begin(interpreter.get_data(args[0]).get_label());
}

fn call(interpreter: &mut Interpreter, args: &[usize]) {
    interpreter.call(interpreter.get_data(args[0]).get_label());
}

fn choose(interpreter: &mut Interpreter, args: &[usize]) {
    let (cond, then_op, else_op) = pop!(3; interpreter; args);

    interpreter.push(if cond.get_boolean() { then_op } else { else_op });
}

fn cmp(interpreter: &mut Interpreter, args: &[usize]) {
    let (lhs, rhs) = pop!(2; interpreter; args);
    let ordering = lhs.try_compare(&rhs);

    match ordering {
        Some(ordering) => match ordering {
            Ordering::Less => interpreter.push(Operand::I32(-1)),
            Ordering::Equal => interpreter.push(Operand::I32(0)),
            Ordering::Greater => interpreter.push(Operand::I32(1))
        },
        None => panic!("expected comparable operands.")
    };
}

fn depth(interpreter: &mut Interpreter, _: &[usize]) {
    let n = interpreter.depth();

    interpreter.push(Operand::U32(n));
}

fn dip(interpreter: &mut Interpreter, args: &[usize]) {
    let code = pop!(1; interpreter; args);
    let op = interpreter.pop();

    interpreter.jump(code.get_label());
    interpreter.push(op);
}

fn dipn(interpreter: &mut Interpreter, args: &[usize]) {
    let (n, code) = pop!(2; interpreter; args);
    let mut ops = vec![];
    let oplen = n.get_as_isize();

    for _i in 0..oplen { ops.push(interpreter.pop()); }

    interpreter.jump(code.get_label());

    for op in ops { interpreter.push(op); }
}

fn div(interpreter: &mut Interpreter, args: &[usize]) { 
    arithmetic_instruction!(interpreter; args; /; div)
}

fn divc(interpreter: &mut Interpreter, args: &[usize]) {
    let (lhs, rhs) = pop!(2; interpreter; args);

    match (lhs, rhs) {
        (Operand::F32(m), Operand::F32(n)) => interpreter.push(Operand::F32(m / n)),
        (Operand::F64(m), Operand::F64(n)) => interpreter.push(Operand::F64(m / n)),
        (Operand::I8(m), Operand::I8(n)) => interpreter.push(Operand::I8((m + 1) / n)),
        (Operand::I16(m), Operand::I16(n)) => interpreter.push(Operand::I16((m + 1) / n)),
        (Operand::I32(m), Operand::I32(n)) => interpreter.push(Operand::I32((m + 1) / n)),
        (Operand::I64(m), Operand::I64(n)) => interpreter.push(Operand::I64((m + 1) / n)),
        (Operand::U8(m), Operand::U8(n)) => interpreter.push(Operand::U8((m + 1) / n)),
        (Operand::U16(m), Operand::U16(n)) => interpreter.push(Operand::U16((m + 1) / n)),
        (Operand::U32(m), Operand::U32(n)) => interpreter.push(Operand::U32((m + 1) / n)),
        (Operand::U64(m), Operand::U64(n)) => interpreter.push(Operand::U64((m + 1) / n)),
        _ => panic!("expected numeric operands")
    }
}

fn dup(interpreter: &mut Interpreter, _: &[usize]) { interpreter.dup(); }

fn dupn(interpreter: &mut Interpreter, args: &[usize]) {
    let count = pop!(1; interpreter; args).get_as_isize();

    interpreter.dupn(if count < 0 { 0 } else { count as usize });
}

fn end(interpreter: &mut Interpreter, _: &[usize]) { interpreter.end(); }

fn eq(interpreter: &mut Interpreter, args: &[usize]) { logical_instruction!(interpreter; args; ==) }

fn f32_(interpreter: &mut Interpreter, args: &[usize]) {
    let op = pop!(1; interpreter; args);

    if matches!(op, Operand::F32(_)) {
        interpreter.push(op);
    } else {
        match op {
            Operand::F64(n) => interpreter.push(Operand::F32(n as f32)),
            Operand::Boolean(n) => interpreter.push(Operand::F32(if n { 1.0 } else { 0.0 })),
            Operand::I8(n) => interpreter.push(Operand::F32(n as f32)),
            Operand::I16(n) => interpreter.push(Operand::F32(n as f32)),
            Operand::I64(n) => interpreter.push(Operand::F32(n as f32)),
            Operand::U8(n) => interpreter.push(Operand::F32(n as f32)),
            Operand::U32(n) => interpreter.push(Operand::F32(n as f32)),
            Operand::U64(n) => interpreter.push(Operand::F32(n as f32)),
            Operand::U16(n) => interpreter.push(Operand::F32(n as f32)),
            _ => panic!("expected numeric operand")
        }
    }
}

fn f64_(interpreter: &mut Interpreter, args: &[usize]) {
    let op = pop!(1; interpreter; args);

    if matches!(op, Operand::F64(_)) {
        interpreter.push(op);
    } else {
        match op {
            Operand::F32(n) => interpreter.push(Operand::F64(n as f64)),
            Operand::Boolean(n) => interpreter.push(Operand::F32(if n { 1.0 } else { 0.0 })),
            Operand::I8(n) => interpreter.push(Operand::F64(n as f64)),
            Operand::I16(n) => interpreter.push(Operand::F64(n as f64)),
            Operand::I64(n) => interpreter.push(Operand::F64(n as f64)),
            Operand::U8(n) => interpreter.push(Operand::F64(n as f64)),
            Operand::U32(n) => interpreter.push(Operand::F64(n as f64)),
            Operand::U64(n) => interpreter.push(Operand::F64(n as f64)),
            Operand::U16(n) => interpreter.push(Operand::F64(n as f64)),
            _ => panic!("expected integral operand")
        }
    }
}

fn ge(interpreter: &mut Interpreter, args: &[usize]) { logical_instruction!(interpreter; args; >=) }

fn get(interpreter: &mut Interpreter, args: &[usize]) {
    let var_name = interpreter.get_data(args[0]).get_address();
    let op = interpreter.load(var_name);

    interpreter.push(*op);
}

fn getx(interpreter: &mut Interpreter, args: &[usize]) {
    let var_name = interpreter.get_data(args[0]).get_address();
    let op = interpreter.load(var_name);

    interpreter.call(op.get_label());
}

fn gt(interpreter: &mut Interpreter, args: &[usize]) { logical_instruction!(interpreter; args; >) }

fn stop(interpreter: &mut Interpreter, _: &[usize]) { interpreter.halt(); }

fn i8_(interpreter: &mut Interpreter, args: &[usize]) {
    match pop!(1; interpreter; args) {
        Operand::I8(n) => interpreter.push(Operand::I8(n)),
        Operand::Boolean(n) => interpreter.push(Operand::I8(if n { 1 } else { 0 })),
        Operand::F32(n) => interpreter.push(Operand::I8(n as i8)),
        Operand::F64(n) => interpreter.push(Operand::I8(n as i8)),
        Operand::I16(n) => interpreter.push(Operand::I8(n as i8)),
        Operand::I32(n) => interpreter.push(Operand::I8(n as i8)),
        Operand::I64(n) => interpreter.push(Operand::I8(n as i8)),
        Operand::U8(n) => interpreter.push(Operand::I8(n as i8)),
        Operand::U32(n) => interpreter.push(Operand::I8(n as i8)),
        Operand::U64(n) => interpreter.push(Operand::I8(n as i8)),
        Operand::U16(n) => interpreter.push(Operand::I8(n as i8)),
        _ => panic!("expected integral operand")
    }
}

fn i16_(interpreter: &mut Interpreter, args: &[usize]) {
    match pop!(1; interpreter; args) {
        Operand::I16(n) => interpreter.push(Operand::I16(n)),
        Operand::Boolean(n) => interpreter.push(Operand::I16(if n { 1 } else { 0 })),
        Operand::F32(n) => interpreter.push(Operand::I16(n as i16)),
        Operand::F64(n) => interpreter.push(Operand::I16(n as i16)),
        Operand::I8(n) => interpreter.push(Operand::I16(n as i16)),
        Operand::I32(n) => interpreter.push(Operand::I16(n as i16)),
        Operand::I64(n) => interpreter.push(Operand::I16(n as i16)),
        Operand::U8(n) => interpreter.push(Operand::I16(n as i16)),
        Operand::U16(n) => interpreter.push(Operand::I16(n as i16)),
        Operand::U32(n) => interpreter.push(Operand::I16(n as i16)),
        Operand::U64(n) => interpreter.push(Operand::I16(n as i16)),
        _ => panic!("expected integral operand")
    }
}

fn i32_(interpreter: &mut Interpreter, args: &[usize]) {
    match pop!(1; interpreter; args) {
        Operand::I32(n) => interpreter.push(Operand::I32(n)),
        Operand::Boolean(n) => interpreter.push(Operand::I32(if n { 1 } else { 0 })),
        Operand::F32(n) => interpreter.push(Operand::I32(n as i32)),
        Operand::F64(n) => interpreter.push(Operand::I32(n as i32)),
        Operand::I8(n) => interpreter.push(Operand::I32(n as i32)),
        Operand::I16(n) => interpreter.push(Operand::I32(n as i32)),
        Operand::I64(n) => interpreter.push(Operand::I32(n as i32)),
        Operand::U8(n) => interpreter.push(Operand::I32(n as i32)),
        Operand::U32(n) => interpreter.push(Operand::I32(n as i32)),
        Operand::U64(n) => interpreter.push(Operand::I32(n as i32)),
        Operand::U16(n) => interpreter.push(Operand::I32(n as i32)),
        _ => panic!("expected integral operand")
    }
}

fn i64_(interpreter: &mut Interpreter, args: &[usize]) {
    match pop!(1; interpreter; args) {
        Operand::I64(n) => interpreter.push(Operand::I64(n)),
        Operand::Boolean(n) => interpreter.push(Operand::I64(if n { 1 } else { 0 })),
        Operand::F32(n) => interpreter.push(Operand::I64(n as i64)),
        Operand::F64(n) => interpreter.push(Operand::I64(n as i64)),
        Operand::I8(n) => interpreter.push(Operand::I64(n as i64)),
        Operand::I16(n) => interpreter.push(Operand::I64(n as i64)),
        Operand::I32(n) => interpreter.push(Operand::I64(n as i64)),
        Operand::U8(n) => interpreter.push(Operand::I64(n as i64)),
        Operand::U32(n) => interpreter.push(Operand::I64(n as i64)),
        Operand::U16(n) => interpreter.push(Operand::I64(n as i64)),
        Operand::U64(n) => interpreter.push(Operand::I64(n as i64)),
        _ => panic!("expected integral operand")
    }
}

fn if_(interpreter: &mut Interpreter, args: &[usize]) {
    let (condition, block) = pop!(2; interpreter; args);

    if condition.get_boolean() { interpreter.jump(block.get_label()); }
}

fn ifn(interpreter: &mut Interpreter, args: &[usize]) {
    let (cond, block) = pop!(2; interpreter; args);

    if !cond.get_boolean() { interpreter.jump(block.get_label()); }
}

fn ifte(interpreter: &mut Interpreter, args: &[usize]) {
    let (condition, then_block, else_block) = pop!(3; interpreter; args);

    interpreter.jump(if condition.get_boolean() {
        then_block.get_label()
    } else {
        else_block.get_label()
    });
}

fn ifnte(interpreter: &mut Interpreter, args: &[usize]) {
    let (condition, then_block, else_block) = pop!(3; interpreter; args);

    interpreter.jump(if condition.get_boolean() {
        else_block.get_label()
    } else {
        then_block.get_label()
    });
}

fn j(interpreter: &mut Interpreter, args: &[usize]) {
    let op = pop!(1; interpreter; args);

    interpreter.jump(op.get_label());
}

fn jeq(interpreter: &mut Interpreter, args: &[usize]) { jump_instruction!(interpreter; args; ==) }

fn jge(interpreter: &mut Interpreter, args: &[usize]) { jump_instruction!(interpreter; args; >=) }

fn jgt(interpreter: &mut Interpreter, args: &[usize]) { jump_instruction!(interpreter; args; >) }

fn jle(interpreter: &mut Interpreter, args: &[usize]) { jump_instruction!(interpreter; args; <=) }

fn jlo(interpreter: &mut Interpreter, args: &[usize]) {
    jump_instruction!(and one; interpreter; args; 1);
}

fn jlt(interpreter: &mut Interpreter, args: &[usize]) { jump_instruction!(interpreter; args; <) }

fn jlz(interpreter: &mut Interpreter, args: &[usize]) {
    jump_instruction!(and one; interpreter; args; 0);
}

fn jne(interpreter: &mut Interpreter, args: &[usize]) { jump_instruction!(interpreter; args; !=) }

fn jng(interpreter: &mut Interpreter, args: &[usize]) {
    let label = interpreter.get_data(args[0]).clone();
    let instruction_arguments = &args[1..];
    let lhs = pop!(1; interpreter; instruction_arguments);

    let condition =
        match lhs {
            Operand::F32(m) => m < 0.0f32,
            Operand::F64(m) => m < 0.0f64,
            Operand::I8(m) => m < 0,
            Operand::I16(m) => m < 0,
            Operand::I32(m) => m < 0,
            Operand::I64(m) => m < 0,
            Operand::Boolean(_)
            | Operand::U8(_)
            | Operand::U16(_)
            | Operand::U32(_)
            | Operand::U64(_) => false,
            _ => panic!("expected numeric operands")
        };

    if condition { interpreter.jump(label.get_label()); }
}

fn jnz(interpreter: &mut Interpreter, args: &[usize]) { 
    jump_instruction!(zero; interpreter; args; !=)
}

fn jpz(interpreter: &mut Interpreter, args: &[usize]) { 
    jump_instruction!(zero; interpreter; args; >)
}

fn jz(interpreter: &mut Interpreter, args: &[usize]) { 
    jump_instruction!(zero; interpreter; args; ==)
}

fn jzn(interpreter: &mut Interpreter, args: &[usize]) {
    jump_instruction!(zero; interpreter; args; <=)
}

fn jzp(interpreter: &mut Interpreter, args: &[usize]) {
    let label = interpreter.get_data(args[0]).clone();
    let instruction_arguments = &args[1..];
    let lhs = pop!(1; interpreter; instruction_arguments);

    let condition =
        match lhs {
            Operand::Boolean(_)
            | Operand::U8(_)
            | Operand::U16(_)
            | Operand::U32(_)
            | Operand::U64(_) => true,
            Operand::F32(m) => m >= 0.0f32,
            Operand::F64(m) => m >= 0.0f64,
            Operand::I8(m) => m >= 0,
            Operand::I16(m) => m >= 0,
            Operand::I32(m) => m >= 0,
            Operand::I64(m) => m >= 0,
            _ => panic!("expected numeric operands")
        };

    if condition { interpreter.jump(label.get_label()); }
}

fn le(interpreter: &mut Interpreter, args: &[usize]) {
    logical_instruction!(interpreter; args; <=) 
}

fn loop_(interpreter: &mut Interpreter, _: &[usize]) { interpreter.loop_(); }

fn lt(interpreter: &mut Interpreter, args: &[usize]) { 
    logical_instruction!(interpreter; args; <) 
}

fn mnmx(interpreter: &mut Interpreter, args: &[usize]) {
    let (mut lhs, mut rhs) = pop!(2; interpreter; args);
    let ordering = lhs.try_compare(&rhs);

    match ordering {
        Some(ordering) => {
            if ordering == Ordering::Greater { (lhs, rhs) = (rhs, lhs); }

            interpreter.push(lhs);
            interpreter.push(rhs);
        },
        None => panic!("expected comparable operands.")
    };
}

fn mul(interpreter: &mut Interpreter, args: &[usize]) { 
    arithmetic_instruction!(interpreter; args; *; wrapping_mul) 
}

fn nand(interpreter: &mut Interpreter, args: &[usize]) { 
    bitwise_instruction!(invert; interpreter; args; &; &&) 
}

fn ne(interpreter: &mut Interpreter, args: &[usize]) { 
    logical_instruction!(interpreter; args; !=) 
}

fn neg(interpreter: &mut Interpreter, args: &[usize]) {
    let lhs = pop!(1; interpreter; args);

    match lhs {
        Operand::F32(m) => interpreter.push(Operand::F32(-m)),
        Operand::F64(m) => interpreter.push(Operand::F64(-m)),
        Operand::I8(m) => interpreter.push(Operand::I8(-m)),
        Operand::I32(m) => interpreter.push(Operand::I32(-m)),
        Operand::I64(m) => interpreter.push(Operand::I64(-m)),
        Operand::I16(m) => interpreter.push(Operand::I16(-m)),
        Operand::U8(m) => interpreter.push(Operand::U8((!m).wrapping_add(1))),
        Operand::U32(m) => interpreter.push(Operand::U32((!m).wrapping_add(1))),
        Operand::U64(m) => interpreter.push(Operand::U64((!m).wrapping_add(1))),
        Operand::U16(m) => interpreter.push(Operand::U16((!m).wrapping_add(1))),
        _ => panic!("expected numeric operand")
    }
}

fn nor(interpreter: &mut Interpreter, args: &[usize]) { 
    bitwise_instruction!(invert; interpreter; args; |; ||)
}

fn not(interpreter: &mut Interpreter, args: &[usize]) {
    match pop!(1; interpreter; args) {
        Operand::Boolean(m) => interpreter.push(Operand::Boolean(!m)),
        Operand::I8(m) => interpreter.push(Operand::I8(!m)),
        Operand::I32(m) => interpreter.push(Operand::I32(!m)),
        Operand::I64(m) => interpreter.push(Operand::I64(!m)),
        Operand::I16(m) => interpreter.push(Operand::I16(!m)),
        Operand::U8(m) => interpreter.push(Operand::U8(!m)),
        Operand::U32(m) => interpreter.push(Operand::U32(!m)),
        Operand::U64(m) => interpreter.push(Operand::U64(!m)),
        Operand::U16(m) => interpreter.push(Operand::U16(!m)),
        _ => panic!("expected integral operands")
    }
}

fn or(interpreter: &mut Interpreter, args: &[usize]) { 
    bitwise_instruction!(interpreter; args; |; ||)
}

fn orn(interpreter: &mut Interpreter, args: &[usize]) { 
    bitwise_instruction!(op not; interpreter; args; |; ||)
}

fn over(interpreter: &mut Interpreter, _: &[usize]) { interpreter.over(); }

fn pop(interpreter: &mut Interpreter, _: &[usize]) { interpreter.pop(); }

fn print(interpreter: &mut Interpreter, args: &[usize]) {
    if args.len() == 0 {
        print!("{}", interpreter.pop().to_string());
    } else {
        for arg in args {
            let data = interpreter.get_data(*arg);
            print!("{}", data.to_string());
        }
    }
}

fn println(interpreter: &mut Interpreter, args: &[usize]) {
    if args.len() == 0 {
        println!("{}", interpreter.pop().to_string());
    } else {
        for arg in args {
            let data = interpreter.get_data(*arg);
            println!("{}", data.to_string());
        }
    }
}

fn push(interpreter: &mut Interpreter, args: &[usize]) {
    for arg in args {
        let data = interpreter.get_data(*arg);
        interpreter.push(*data);
    }
}

fn rem(interpreter: &mut Interpreter, args: &[usize]) {
    arithmetic_instruction!(interpreter; args; %; rem)
}

fn ret(interpreter: &mut Interpreter, _: &[usize]) { interpreter.return_(); }

fn rotl(interpreter: &mut Interpreter, _: &[usize]) { interpreter.rotl(); }

fn rotr(interpreter: &mut Interpreter, _: &[usize]) { interpreter.rotr(); }

fn set(interpreter: &mut Interpreter, args: &[usize]) {
    let var = interpreter.get_data(args[0]).get_address();
    let oargs = &args[1..];
    let op = pop!(1; interpreter; oargs);

    interpreter.store(var, op);
}

fn setx(interpreter: &mut Interpreter, args: &[usize]) {
    let var = interpreter.get_data(args[0]).get_address();
    let oargs = &args[1..];
    let op = pop!(1; interpreter; oargs);
    let next_label = op.get_label();

    interpreter.store(var, op);
    interpreter.call(next_label);
}

fn shl(interpreter: &mut Interpreter, args: &[usize]) {
    let (lhs, rhs) = pop!(2; interpreter; args);

    match rhs {
        Operand::U32(n) => {
            match lhs {
                Operand::I8(m) => interpreter.push(Operand::I8(m.wrapping_shl(n))),
                Operand::I32(m) => interpreter.push(Operand::I32(m.wrapping_shl(n))),
                Operand::I64(m) => interpreter.push(Operand::I64(m.wrapping_shl(n))),
                Operand::I16(m) => interpreter.push(Operand::I16(m.wrapping_shl(n))),
                Operand::U8(m) => interpreter.push(Operand::U8(m.wrapping_shl(n))),
                Operand::U32(m) => interpreter.push(Operand::U32(m.wrapping_shl(n))),
                Operand::U64(m) => interpreter.push(Operand::U64(m.wrapping_shl(n))),
                Operand::U16(m) => interpreter.push(Operand::U16(m.wrapping_shl(n))),
                _ => panic!("expected integral operand")
            }
        },
        _ => panic!("expected `DWord` operand")
    }
}

fn shr(interpreter: &mut Interpreter, args: &[usize]) {
    let (lhs, rhs) = pop!(2; interpreter; args);

    match rhs {
        Operand::U32(n) => {
            match lhs {
                Operand::I8(m) => interpreter.push(Operand::I8(m.wrapping_shr(n))),
                Operand::I32(m) => interpreter.push(Operand::I32(m.wrapping_shr(n))),
                Operand::I64(m) => interpreter.push(Operand::I64(m.wrapping_shr(n))),
                Operand::I16(m) => interpreter.push(Operand::I16(m.wrapping_shr(n))),
                Operand::U8(m) => interpreter.push(Operand::U8(m.wrapping_shr(n))),
                Operand::U32(m) => interpreter.push(Operand::U32(m.wrapping_shr(n))),
                Operand::U64(m) => interpreter.push(Operand::U64(m.wrapping_shr(n))),
                Operand::U16(m) => interpreter.push(Operand::U16(m.wrapping_shr(n))),
                _ => panic!("expected integral operand")
            }
        },
        _ => panic!("expected `DWord` operand")
    }
}

fn sqrt(interpreter: &mut Interpreter, args: &[usize]) {
    let lhs = pop!(1; interpreter; args);

    match lhs {
        Operand::F32(m) => interpreter.push(Operand::F32(m.sqrt())),
        Operand::F64(m) => interpreter.push(Operand::F64(m.sqrt())),
        Operand::I8(m) => interpreter.push(Operand::I8(m.isqrt())),
        Operand::I32(m) => interpreter.push(Operand::I32(m.isqrt())),
        Operand::I64(m) => interpreter.push(Operand::I64(m.isqrt())),
        Operand::I16(m) => interpreter.push(Operand::I16(m.isqrt())),
        Operand::U8(m) => interpreter.push(Operand::U8(m.isqrt())),
        Operand::U32(m) => interpreter.push(Operand::U32(m.isqrt())),
        Operand::U64(m) => interpreter.push(Operand::U64(m.isqrt())),
        Operand::U16(m) => interpreter.push(Operand::U16(m.isqrt())),
        _ => panic!("expected numeric operand")
    }
}

fn sub(interpreter: &mut Interpreter, args: &[usize]) { 
    arithmetic_instruction!(interpreter; args; -; wrapping_sub) 
}

fn swap(interpreter: &mut Interpreter, _: &[usize]) { interpreter.swap(); }

fn u8_(interpreter: &mut Interpreter, args: &[usize]) {
    match pop!(1; interpreter; args) {
        Operand::U8(n) => interpreter.push(Operand::U8(n)),
        Operand::Boolean(n) => interpreter.push(Operand::U8(if n { 1 } else { 0 })),
        Operand::F32(n) => interpreter.push(Operand::U8(n as u8)),
        Operand::F64(n) => interpreter.push(Operand::U8(n as u8)),
        Operand::I8(n) => interpreter.push(Operand::U8(n as u8)),
        Operand::I16(n) => interpreter.push(Operand::U8(n as u8)),
        Operand::I32(n) => interpreter.push(Operand::U8(n as u8)),
        Operand::I64(n) => interpreter.push(Operand::U8(n as u8)),
        Operand::U32(n) => interpreter.push(Operand::U8(n as u8)),
        Operand::U64(n) => interpreter.push(Operand::U8(n as u8)),
        Operand::U16(n) => interpreter.push(Operand::U8(n as u8)),
        _ => panic!("expected integral operand")
    }
}

fn u16_(interpreter: &mut Interpreter, args: &[usize]) {
    match pop!(1; interpreter; args) {
        Operand::U16(n) => interpreter.push(Operand::U16(n)),
        Operand::Boolean(n) => interpreter.push(Operand::U16(if n { 1 } else { 0 })),
        Operand::F32(n) => interpreter.push(Operand::U16(n as u16)),
        Operand::F64(n) => interpreter.push(Operand::U16(n as u16)),
        Operand::I8(n) => interpreter.push(Operand::U16(n as u16)),
        Operand::I16(n) => interpreter.push(Operand::U16(n as u16)),
        Operand::I32(n) => interpreter.push(Operand::U16(n as u16)),
        Operand::I64(n) => interpreter.push(Operand::U16(n as u16)),
        Operand::U8(n) => interpreter.push(Operand::U16(n as u16)),
        Operand::U32(n) => interpreter.push(Operand::U16(n as u16)),
        Operand::U64(n) => interpreter.push(Operand::U16(n as u16)),
        _ => panic!("expected integral operand")
    }
}

fn u32_(interpreter: &mut Interpreter, args: &[usize]) {
    match pop!(1; interpreter; args) {
        Operand::U32(n) => interpreter.push(Operand::U32(n)),
        Operand::Boolean(n) => interpreter.push(Operand::U32(if n { 1 } else { 0 })),
        Operand::F32(n) => interpreter.push(Operand::U32(n as u32)),
        Operand::F64(n) => interpreter.push(Operand::U32(n as u32)),
        Operand::I8(n) => interpreter.push(Operand::U32(n as u32)),
        Operand::I16(n) => interpreter.push(Operand::U32(n as u32)),
        Operand::I32(n) => interpreter.push(Operand::U32(n as u32)),
        Operand::I64(n) => interpreter.push(Operand::U32(n as u32)),
        Operand::U8(n) => interpreter.push(Operand::U32(n as u32)),
        Operand::U64(n) => interpreter.push(Operand::U32(n as u32)),
        Operand::U16(n) => interpreter.push(Operand::U32(n as u32)),
        _ => panic!("expected integral operand")
    }
}

fn u64_(interpreter: &mut Interpreter, args: &[usize]) {
    match pop!(1; interpreter; args) {
        Operand::U64(n) => interpreter.push(Operand::U64(n)),
        Operand::Boolean(n) => interpreter.push(Operand::U64(if n { 1 } else { 0 })),
        Operand::F32(n) => interpreter.push(Operand::U64(n as u64)),
        Operand::F64(n) => interpreter.push(Operand::U64(n as u64)),
        Operand::I8(n) => interpreter.push(Operand::U64(n as u64)),
        Operand::I16(n) => interpreter.push(Operand::U64(n as u64)),
        Operand::I32(n) => interpreter.push(Operand::U64(n as u64)),
        Operand::I64(n) => interpreter.push(Operand::U64(n as u64)),
        Operand::U8(n) => interpreter.push(Operand::U64(n as u64)),
        Operand::U32(n) => interpreter.push(Operand::U64(n as u64)),
        Operand::U16(n) => interpreter.push(Operand::U64(n as u64)),
        _ => panic!("expected integral operand")
    }
}

fn xor(interpreter: &mut Interpreter, args: &[usize]) { 
    bitwise_instruction!(interpreter; args; ^; ^)
}

fn xorn (interpreter: &mut Interpreter, args: &[usize]) {
    bitwise_instruction!(op not; interpreter; args; ^; ^) 
}

fn xnor(interpreter: &mut Interpreter, args: &[usize]) { 
    bitwise_instruction!(invert; interpreter; args; ^; ^) 
}

struct Counter { value: usize }

impl Counter {
    fn new() -> Counter { Counter { value: 0 } }

    fn next(&mut self) -> usize {
        let next = self.value;

        self.value += 1;

        next
    }
}

macro_rules! insert_instruction {
    ($table:expr; $opcode:expr; $method:ident; $arity:expr) => {
        $table.insert(Instruction::new(stringify!($method), $opcode, $arity, $method));
    };
}

fn instruction_table() -> InstructionTable {
    let mut table = InstructionTable::new();
    let mut counter = Counter::new();

    insert_instruction!(table; counter.next(); stop; (0, 0));
    insert_instruction!(table; counter.next(); begin; (1, 1));
    insert_instruction!(table; counter.next(); end; (0, 0));
    insert_instruction!(table; counter.next(); call; (1, 1));
    insert_instruction!(table; counter.next(); ret; (0, 0));
    insert_instruction!(table; counter.next(); j; (1, 1));
    insert_instruction!(table; counter.next(); jng; (1, 2));
    insert_instruction!(table; counter.next(); jzn; (1, 2));
    insert_instruction!(table; counter.next(); jz; (1, 2));
    insert_instruction!(table; counter.next(); jnz; (1, 2));
    insert_instruction!(table; counter.next(); jzp; (1, 2));
    insert_instruction!(table; counter.next(); jpz; (1, 2));
    insert_instruction!(table; counter.next(); jeq; (1, 3));
    insert_instruction!(table; counter.next(); jne; (1, 3));
    insert_instruction!(table; counter.next(); jge; (1, 3));
    insert_instruction!(table; counter.next(); jgt; (1, 3));
    insert_instruction!(table; counter.next(); jle; (1, 3));
    insert_instruction!(table; counter.next(); jlt; (1, 3));
    insert_instruction!(table; counter.next(); jlo; (1, 3));
    insert_instruction!(table; counter.next(); jlz; (1, 3));
    table.insert(Instruction::new("loop", counter.next(), (0, 0), loop_));
    
    insert_instruction!(table; counter.next(); not; (0, 1));
    insert_instruction!(table; counter.next(); or; (0, 2));
    insert_instruction!(table; counter.next(); orn; (0, 2));
    insert_instruction!(table; counter.next(); nor; (0, 2));
    insert_instruction!(table; counter.next(); xor; (0, 1));
    insert_instruction!(table; counter.next(); xorn; (0, 1));
    insert_instruction!(table; counter.next(); xnor; (0, 1));
    insert_instruction!(table; counter.next(); and; (0, 2));
    insert_instruction!(table; counter.next(); andn; (0, 2));
    insert_instruction!(table; counter.next(); nand; (0, 2));

    insert_instruction!(table; counter.next(); eq; (0, 2));
    insert_instruction!(table; counter.next(); ne; (0, 2));
    insert_instruction!(table; counter.next(); ge; (0, 2));
    insert_instruction!(table; counter.next(); gt; (0, 2));
    insert_instruction!(table; counter.next(); le; (0, 2));
    insert_instruction!(table; counter.next(); lt; (0, 2));
    insert_instruction!(table; counter.next(); cmp; (0, 2));
    insert_instruction!(table; counter.next(); mnmx; (0, 2));

    insert_instruction!(table; counter.next(); shl; (0, 2));
    insert_instruction!(table; counter.next(); shr; (0, 2));
    insert_instruction!(table; counter.next(); add; (0, 2));
    insert_instruction!(table; counter.next(); sub; (0, 2));
    insert_instruction!(table; counter.next(); mul; (0, 2));
    insert_instruction!(table; counter.next(); div; (0, 2));
    insert_instruction!(table; counter.next(); divc; (0, 2));
    insert_instruction!(table; counter.next(); rem; (0, 2));
    insert_instruction!(table; counter.next(); neg; (0, 1));
    insert_instruction!(table; counter.next(); sqrt; (0, 1));

    table.insert(Instruction::new("f32", counter.next(), (0, 1), f32_));
    table.insert(Instruction::new("f64", counter.next(), (0, 1), f64_));
    table.insert(Instruction::new("i8", counter.next(), (0, 1), i8_));
    table.insert(Instruction::new("i16", counter.next(), (0, 1), i16_));
    table.insert(Instruction::new("i32", counter.next(), (0, 1), i32_));
    table.insert(Instruction::new("i64", counter.next(), (0, 1), i64_));
    table.insert(Instruction::new("u8", counter.next(), (0, 1), u8_));
    table.insert(Instruction::new("u16", counter.next(), (0, 1), u16_));
    table.insert(Instruction::new("u32", counter.next(), (0, 1), u32_));
    table.insert(Instruction::new("u64", counter.next(), (0, 1), u64_));

    insert_instruction!(table; counter.next(); depth; (0, 0));
    insert_instruction!(table; counter.next(); push; (-1, -1));
    insert_instruction!(table; counter.next(); pop; (0, 0));
    insert_instruction!(table; counter.next(); dip; (0, 1));
    insert_instruction!(table; counter.next(); dipn; (0, 2));
    insert_instruction!(table; counter.next(); dup; (0, 0));
    insert_instruction!(table; counter.next(); dupn; (0, 1));
    insert_instruction!(table; counter.next(); swap; (0, 0));
    insert_instruction!(table; counter.next(); rotl; (0, 0));
    insert_instruction!(table; counter.next(); rotr; (0, 0));
    insert_instruction!(table; counter.next(); over; (0, 0));
    
    table.insert(Instruction::new("if", counter.next(), (0, 0), if_));
    insert_instruction!(table; counter.next(); ifn; (0, 0));
    insert_instruction!(table; counter.next(); ifte; (0, 0));
    insert_instruction!(table; counter.next(); ifnte; (0, 0));
    insert_instruction!(table; counter.next(); choose; (0, 3));

    insert_instruction!(table; counter.next(); get; (1, 1));
    insert_instruction!(table; counter.next(); getx; (1, 1));
    insert_instruction!(table; counter.next(); set; (1, 2));
    insert_instruction!(table; counter.next(); setx; (1, 2));
    insert_instruction!(table; counter.next(); print; (-1, -1));
    insert_instruction!(table; counter.next(); println; (-1, -1));
    
    table
}

pub static BASYS: LazyLock<InstructionTable> = LazyLock::new(|| instruction_table());