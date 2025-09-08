use std::collections::HashMap;
use std::ops::Index;
use crate::interpreter::Interpreter;

pub(crate) type InstructionMethod = fn(virtual_machine: &mut Interpreter, arguments: &[usize]);

pub(crate) struct Instruction {
    pub opcode: usize,
    pub name: String,
    pub arity: (i32, i32),
    pub method: InstructionMethod
}

impl Instruction {
    pub fn new(
        name: &str,
        opcode: usize,
        arity: (i32, i32),
        method: InstructionMethod
    ) -> Self {
        Instruction { opcode, name: String::from(name), arity, method }
    }
}


pub(crate) struct InstructionTable(HashMap<usize, Instruction>);

impl InstructionTable {
    pub fn new() -> InstructionTable { InstructionTable(HashMap::new()) }

    pub fn get_instruction(&self, name: &str) -> &Instruction {
        self.0.values()
            .find(|inst| inst.name == name)
            .expect(&format!("instruction `{}` not found", name))
    }

    pub fn get_opcode(&self, opcode: usize) -> &Instruction {
        self.0.get(&opcode).expect(&format!("instruction with op code `{}` not found", opcode))
    }

    pub fn insert(&mut self, inst: Instruction) { self.0.insert(inst.opcode, inst); }
}

impl Index<&usize> for InstructionTable {
    type Output = Instruction;

    fn index(&self, index: &usize) -> &Self::Output { &self.0.index(&index) }
}

impl Index<&str> for InstructionTable {
    type Output = Instruction;

    fn index(&self, index: &str) -> &Self::Output { self.get_instruction(index) }
}