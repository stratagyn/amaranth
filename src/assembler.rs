use std::cmp::Ordering;
use std::collections::HashMap;
use std::fs;
use std::ops::Index;
use std::path::PathBuf;
use pest::iterators::Pair;
use pest::Parser;
use pest_derive::Parser;
use crate::basys::BASYS;

const ENTRY_POINT: &str = ".entry";


macro_rules! parse_integer {
    ($token:expr; $radix:literal) => {
        if $token.contains('u') {
            let tagidx = $token.len() - 3;

            match &$token[tagidx..] {
                "u1" => Atom::U8((u64::from_str_radix($token, $radix).unwrap() & 1) as u8),
                "u8" =>
                    Atom::U8(u64::from_str_radix(&$token[..tagidx], $radix).unwrap() as u8),
                "u16" =>
                    Atom::U16(u64::from_str_radix(&$token[..tagidx], $radix).unwrap() as u16),
                "u32" =>
                    Atom::U32(u64::from_str_radix(&$token[..tagidx], $radix).unwrap() as u32),
                _ => Atom::U64(u64::from_str_radix(&$token[..tagidx], $radix).unwrap()),
            }
        } else if $token.contains('i') {
            let tagidx = $token.len() - 3;

            match &$token[tagidx..] {
                "i1" => {
                    let value = u64::from_str_radix($token, $radix).unwrap() & 1;
                    
                    Atom::I8(((value << 8) - 1) as i8)
                },
                "i8" =>
                    Atom::I8(u64::from_str_radix(&$token[..tagidx], $radix).unwrap() as i8),
                "i16" =>
                    Atom::I16(u64::from_str_radix(&$token[..tagidx], $radix).unwrap() as i16),
                "i32" =>
                    Atom::I32(u64::from_str_radix(&$token[..tagidx], $radix).unwrap() as i32),
                _ => Atom::I64(u64::from_str_radix(&$token[..tagidx], $radix).unwrap() as i64),
            }
        } else {
            match u64::from_str_radix($token, $radix).unwrap() {
                l if l > 0xFFFFFFFFu64 => Atom::I64(l as i64),
                n => Atom::I32(n as i32)
            }
        }
    };
}


pub enum Atom {
    Address(usize),
    Boolean(bool),
    F32(f32),
    F64(f64),
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    Label(String),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Operand {
    Zero,
    Boolean(bool),
    F32(f32),
    F64(f64),
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    Label(usize),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    Address(usize)
}

impl Operand {
    pub fn get_address(&self) -> usize {
        match self {
            Operand::Address(i) => *i,
            _ => panic!("expected address")
        }
    }

    pub fn get_as_isize(&self) -> isize {
        match self {
            Operand::I8(i) => if *i < 0 { 0 } else { *i as isize },
            Operand::I16(i) => if *i < 0 { 0 } else { *i as isize },
            Operand::I32(i) => if *i < 0 { 0 } else { *i as isize },
            Operand::I64(i) => if *i < 0 { 0 } else { *i as isize },
            Operand::U8(i) => *i as isize,
            Operand::U16(i) => *i as isize,
            Operand::U32(i) => *i as isize,
            Operand::U64(i) => *i as isize,
            _ => panic!("expected integral type")
        }
    }

    pub fn get_boolean(&self) -> bool {
        match self {
            Operand::Boolean(b) => *b,
            _ => panic!("expected boolean operand"),
        }
    }

    pub fn get_label(&self) -> usize {
        match self {
            Operand::Label(i) => *i,
            _ => panic!("expected label operand"),
        }
    }

    pub fn to_string(&self) -> String {
        match self {
            Operand::Zero => "".to_string(),
            Operand::Boolean(i) => format!("{}", if *i { "$T" } else { "$F" }),
            Operand::F32(i) => format!("{}", i),
            Operand::F64(i) => format!("{}", i),
            Operand::I8(i) => format!("{}", i),
            Operand::I16(i) => format!("{}", i),
            Operand::I32(i) => format!("{}", i),
            Operand::I64(i) => format!("{}", i),
            Operand::Label(i) => format!("{}", i),
            Operand::Address(i) => format!("{}", i),
            Operand::U8(i) => format!("{}", i),
            Operand::U16(i) => format!("{}", i),
            Operand::U32(i) => format!("{}", i),
            Operand::U64(i) => format!("{}", i),
        }
    }

    pub fn try_compare(&self, other: &Operand) -> Option<Ordering> {
        match (self, other) {
            (Operand::Boolean(a), Operand::Boolean(b)) => a.partial_cmp(b),
            (Operand::F32(a), Operand::F32(b)) => a.partial_cmp(b),
            (Operand::F64(a), Operand::F64(b)) => a.partial_cmp(b),
            (Operand::I8(a), Operand::I8(b)) => a.partial_cmp(b),
            (Operand::I16(a), Operand::I16(b)) => a.partial_cmp(b),
            (Operand::I32(a), Operand::I32(b)) => a.partial_cmp(b),
            (Operand::I64(a), Operand::I64(b)) => a.partial_cmp(b),
            (Operand::U8(a), Operand::U8(b)) => a.partial_cmp(b),
            (Operand::U16(a), Operand::U16(b)) => a.partial_cmp(b),
            (Operand::U32(a), Operand::U32(b)) => a.partial_cmp(b),
            (Operand::U64(a), Operand::U64(b)) => a.partial_cmp(b),
            _ => None
        }
    }
}


#[derive(Parser)]
#[grammar = "_lang_.pest"]
struct Assembler;

pub struct Assembly {
    instructions: Vec<(String, Vec<Atom>)>,
    instruction_count: usize,
    labels: HashMap<String, usize>
}

impl Assembly {
    pub fn parse(file: &PathBuf) -> Assembly {
        let mut code = Assembly {
            instructions: vec![],
            instruction_count: 0,
            labels: HashMap::new(),
        };

        let gnx_path = file.display().to_string();

        let file_contents = fs::read_to_string(file)
            .expect(&format!("failed to read `{}`", gnx_path));

        let parsed = Assembler::parse(Rule::file, &file_contents)
            .expect(&format!("failed to parse `{}`", gnx_path)).next().unwrap();

        for block in parsed.into_inner() {
            match block.as_rule() {
                Rule::block => {
                    let mut block_label = "";
                    let mut instructions = vec![];

                    for token in block.into_inner() {
                        match token.as_rule() {
                            Rule::label => block_label = token.as_str(),
                            Rule::directive => instructions.push(code.parse_directive(token)),
                            _ => unreachable!()
                        }
                    }

                    code.add_block(block_label, instructions);
                },
                Rule::EOI => (),
                _ => unreachable!()
            }
        }

        code
    }

    pub fn len(&self) -> usize { self.instruction_count }

    fn add_block(&mut self, label: &str, instructions: Vec<(String, Vec<Atom>)>) {
        if self.labels.contains_key(label) { panic!("duplicate label: {}", label); }

        self.labels.insert(label.to_string(), self.instruction_count);

        for (_, arguments) in instructions.iter() {
            self.instruction_count += arguments.len() + 2;
        }

        self.instructions.extend(instructions);
    }

    fn parse_code(&mut self, token: Pair<Rule>) -> Atom {
        let block_label = format!("{}", self.instruction_count);
        let mut instructions = vec![];

        for instruction in token.into_inner() {
            match instruction.as_rule() {
                Rule::directive => instructions.push(self.parse_directive(instruction)),
                _ => unreachable!()
            }
        }

        self.add_block(&block_label, instructions);

        Atom::Label(block_label)
    }

    fn parse_directive(&mut self, token: Pair<Rule>) -> (String, Vec<Atom>) {
        let directive = token.into_inner().next().unwrap();

        match directive.as_rule() {
            Rule::variable => {
                let label = Atom::Address(directive.as_str()[1..].parse::<usize>().unwrap());

                ("get".to_string(), vec![label])
            }
            Rule::function_call => {
                let label = Atom::Label(directive.as_str()
                    .trim_start_matches("[[")
                    .trim_end_matches("]]")
                    .to_string()
                );

                ("call".to_string(), vec![label])
            },
            Rule::store_variable => {
                let label = Atom::Address(
                    directive.as_str()
                        .trim_start_matches("[$")
                        .trim_end_matches(']')
                        .parse::<usize>().unwrap()
                );

                ("set".to_string(), vec![label])
            },
            Rule::instruction => self.parse_instruction(directive),
            Rule::operand => ("push".to_string(), vec![self.parse_operand(directive)]),
            _ => unreachable!()
        }
    }

    fn parse_instruction(&mut self, token: Pair<Rule>) -> (String, Vec<Atom>) {
        let mut instruction_name = String::new();
        let mut instruction_arguments = vec![];

        for part in token.into_inner() {
            match part.as_rule() {
                Rule::symbol => instruction_name = self.parse_symbol(part),
                Rule::operand => instruction_arguments.push(self.parse_operand(part)),
                _ => unreachable!()
            }
        }

        (instruction_name, instruction_arguments)
    }

    fn parse_operand(&mut self, token: Pair<Rule>) -> Atom {
        let operand = token.into_inner().next().unwrap();

        match operand.as_rule() {
            Rule::boolean => Atom::Boolean(operand.as_str() == "$T"),
            Rule::integer => Assembly::parse_int(operand.as_str()),
            Rule::real => Assembly::parse_real(operand.as_str()),
            Rule::variable => Atom::Address(operand.as_str()[1..].parse::<usize>().unwrap()),
            Rule::label_parameter => Atom::Label(operand.as_str().to_string()),
            Rule::code => self.parse_code(operand),
            _ => unreachable!()
        }
    }

    fn parse_symbol(&mut self, token: Pair<Rule>) -> String {
        match token.as_str() {
            "+" => String::from("add"),
            "&" => String::from("and"),
            "#" => String::from("depth"),
            "/" => String::from("div"),
            "==" => String::from("eq"),
            ">=" => String::from("ge"),
            ">" => String::from("gt"),
            ":" => String::from("j"),
            "==:" => String::from("jeq"),
            ">=:" => String::from("jge"),
            ">:" => String::from("jgt"),
            "<=:" => String::from("jle"),
            "<:" => String::from("jlt"),
            "!=:" => String::from("jne"),
            "!0:" => String::from("jnz"),
            "=0:" => String::from("jz"),
            "<=" => String::from("le"),
            "@" => String::from("loop"),
            "<" => String::from("lt"),
            "*" => String::from("mul"),
            "!=" => String::from("neq"),
            "!" => String::from("not"),
            "|" => String::from("or"),
            "%" => String::from("rem"),
            ";" => String::from("ret"),
            "<<" => String::from("shl"),
            ">>" => String::from("shr"),
            "-" => String::from("sub"),
            "^" => String::from("xor"),
            idn => idn.to_string()
        }
    }

    fn deconstruct(self) -> (usize, Vec<(String, Vec<Atom>)>, HashMap<String, usize>) {
        (self.instruction_count, self.instructions, self.labels)
    }

    fn parse_int(token: &str) -> Atom {
        if token.starts_with("0x") {
            let digits = &token[2..];
            parse_integer!(digits; 16)
        } else if token.starts_with("0b") {
            let digits = &token[2..];
            parse_integer!(digits; 2)
        } else if token.starts_with("0o") {
            let digits = &token[2..];
            parse_integer!(digits; 8)
        } else {
            parse_integer!(token; 10)
        }
    }

    fn parse_real(token: &str) -> Atom {
        if token.contains('f') {
            let tag_idx = token.len() - 3;

            match &token[tag_idx..] {
                "f32" => Atom::F32(token[..tag_idx].parse::<f64>().unwrap() as f32),
                _ => Atom::F64(token[..tag_idx].parse::<f64>().unwrap()),
            }
        } else {
            Atom::F64(token.parse::<f64>().unwrap())
        }
    }
}

pub(crate) struct Code {
    data: Vec<Operand>,
    entry_point: usize,
    instructions: Vec<usize>,
    instruction_count: usize,
    labels: HashMap<String, usize>
}

impl Code {
    pub fn entry_point(&self) -> usize { self.entry_point }

    pub fn len(&self) -> usize { self.instruction_count }

    pub(crate) fn get_data(&self, index: usize) -> Option<&Operand> { self.data.get(index) }

    fn add(&mut self, name: String, arguments: Vec<Atom>) {
        let signature = BASYS.get_instruction(&name);
        let arguments_length = arguments.len() as i32;
        let minimum_arity = signature.arity.0;
        let maximum_arity = signature.arity.1;
        let bounded_arity = minimum_arity >= 0;

        if bounded_arity && (arguments_length < minimum_arity || arguments_length > maximum_arity) {
            panic!(
                "`{}` has arity {:?}, but {} arguments were provided.",
                name,
                signature.arity,
                arguments_length
            );
        }

        self.instructions.push(signature.opcode);
        self.instructions.push(arguments_length as usize);

        for argument in arguments {
            self.instructions.push(self.data.len());

            self.data.push(match argument {
                Atom::Address(n) => Operand::Address(n),
                Atom::Boolean(n) => Operand::Boolean(n),
                Atom::F32(n) => Operand::F32(n),
                Atom::F64(n) => Operand::F64(n),
                Atom::I8(n) => Operand::I8(n),
                Atom::I16(n) => Operand::I16(n),
                Atom::I32(n) => Operand::I32(n),
                Atom::I64(n) => Operand::I64(n),
                Atom::U8(n) => Operand::U8(n),
                Atom::U16(n) => Operand::U16(n),
                Atom::U32(n) => Operand::U32(n),
                Atom::U64(n) => Operand::U64(n),
                Atom::Label(l) => Operand::Label(self.labels[&l])
            });
        }
    }
}

impl From<Assembly> for Code {
    fn from(assembly: Assembly) -> Self {
        let (instruction_count, instructions, labels) =
            assembly.deconstruct();

        let entry_point = match labels.get(ENTRY_POINT) {
            Some(label) => *label,
            None => instruction_count
        };

        let mut code = Code {
            data: vec![],
            entry_point,
            instructions: Vec::with_capacity(instruction_count),
            instruction_count,
            labels
        };

        for (name, arguments) in instructions {
            code.add(name, arguments);
        }

        code
    }
}

impl Index<usize> for Code {
    type Output = usize;

    fn index(&self, index: usize) -> &Self::Output {
        &self.instructions[index]
    }
}