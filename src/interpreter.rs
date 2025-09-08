use std::path::PathBuf;
use crate::{assembler::Operand, basys::BASYS};
use crate::assembler::{Assembly, Code};

const MAX_LOCALS_PER_FRAME: usize = 256;

struct FrameStack {
    pub return_points: Vec<(usize, usize)>,
    pub stack: Vec<Operand>,
    pub stack_offset: usize
}

impl FrameStack {
    pub fn new() -> Self {
        Self {
            return_points: vec![],
            stack: vec![],
            stack_offset: 0
        }
    }

    pub fn load(&self, index: usize) -> &Operand {
        if index >= MAX_LOCALS_PER_FRAME {
            panic!("stack index out of bounds");
        }
        
        &self.stack[self.stack_offset + index]
    }
    
    pub fn push(&mut self, return_label: usize, continuation: usize) {
        self.return_points.push((return_label, continuation));
        self.stack_offset = self.stack.len();
        let stack_length = self.stack.len();
        
        self.stack.resize(stack_length + MAX_LOCALS_PER_FRAME, Operand::Zero);
    }

    pub fn pop(&mut self) -> (usize, usize) {
        let (return_label, continuation) = self.return_points.pop()
            .expect("no frame to return from");

        let stack_length = self.stack.len();
        self.stack_offset -= MAX_LOCALS_PER_FRAME;
        self.stack.truncate(stack_length - MAX_LOCALS_PER_FRAME);
        
        (return_label, continuation)
    }
    
    pub fn store(&mut self, index: usize, operand: Operand) {
        if index >= MAX_LOCALS_PER_FRAME {
            panic!("stack index out of bounds");
        }
        
        self.stack[self.stack_offset + index] = operand;
    }
}


macro_rules! interpreter_loop_body {
    ($interpreter:expr, $code_length:expr) => {{
        if $interpreter.instruction_pointer == $code_length { break; }

        let opcode = $interpreter.next_code();
        let instruction = BASYS.get_opcode(opcode);
        let arity = $interpreter.next_code();
        let mut arguments = Vec::with_capacity(arity);

        for _i in 0..arity { arguments.push($interpreter.next_code()); }

        (instruction.method)($interpreter, &arguments);
    }};
}


pub struct Interpreter {
    code: Code,
    current_label: usize,
    instruction_pointer: usize,
    frame_stack: FrameStack,
    jump_stack: Vec<(usize, usize)>,
    operand_stack: Vec<Operand>
}

impl Interpreter {
    pub fn parse(file: &PathBuf) -> Self {
        Interpreter::new(Code::from(Assembly::parse(file)))
    }
    
    pub fn debug(&mut self) {
        let code_length = self.code.len();

        println!("{} :: {:?}", 0, self.operand_stack);

        let mut stack_cycle = 1;

        loop {
            interpreter_loop_body!(self, code_length);
            println!("{} :: {:?}", stack_cycle, self.operand_stack);

            stack_cycle += 1;
        }
    }
    
    pub fn run(&mut self) {
        let code_length = self.code.len();

        loop { interpreter_loop_body!(self, code_length) }
    }

    pub(crate) fn new(code: Code) -> Interpreter {
        let code_length = code.len();
        let instruction_pointer = code.entry_point();
        let mut frame_stack = FrameStack::new();
        
        frame_stack.push(instruction_pointer, code_length);

        Interpreter {
            code,
            current_label: instruction_pointer,
            instruction_pointer,
            frame_stack,
            jump_stack: vec![],
            operand_stack: vec![],
        }
    }

    pub(crate) fn begin(&mut self, label: usize) {
        self.jump_stack.push((self.current_label, self.instruction_pointer));

        self.jump(label);
    }

    pub(crate) fn call(&mut self, label: usize) {
        self.frame_stack.push(self.current_label, self.instruction_pointer);
        
        self.jump(label);
    }

    pub(crate) fn depth(&self) -> u32 { self.operand_stack.len() as u32 }

    pub(crate) fn dup(&mut self) {
        if self.operand_stack.len() > 0 {
            let last = self.operand_stack[self.operand_stack.len() - 1];
            self.operand_stack.push(last);
        } else {
            panic!("empty operand stack");
        }
    }

    pub(crate) fn dupn(&mut self, count: usize) {

        if self.operand_stack.len() > 0 {
            let last = self.operand_stack[self.operand_stack.len() - 1];
            self.operand_stack.resize(self.operand_stack.len() + count, last);
        } else {
            panic!("empty operand stack");
        }
    }

    pub(crate) fn end(&mut self) {
        (self.current_label, self.instruction_pointer) = self.jump_stack.pop()
            .expect("no block to return to");
    }

    pub(crate) fn get_data(&self, index: usize) -> &Operand {
        self.code.get_data(index).expect("no data present")
    }

    pub(crate) fn halt(&mut self) { self.instruction_pointer = self.code.len(); }

    pub(crate) fn jump(&mut self, label: usize) {
        self.current_label = label;
        self.instruction_pointer = label;
    }

    pub(crate) fn load(&self, index: usize) -> &Operand { self.frame_stack.load(index) }

    pub(crate) fn loop_(&mut self) { self.instruction_pointer = self.current_label; }

    pub(crate) fn over(&mut self) {
        let n = self.operand_stack.len();

        if n > 1 {
            let last = (&self.operand_stack[n]).clone();

            self.operand_stack.swap(n - 1, n - 2);
            self.operand_stack.push(last);
        } else {
            panic!("expected two operands");
        }
    }

    pub(crate) fn pop(&mut self) -> Operand { 
        self.operand_stack.pop().expect("empty operand stack") 
    }

    pub(crate) fn push(&mut self, operand: Operand) { self.operand_stack.push(operand); }

    pub(crate) fn return_(&mut self) {
        (self.current_label, self.instruction_pointer) = self.frame_stack.pop();
    }

    pub(crate) fn rotl(&mut self) {
        match self.operand_stack.len() {
            0 | 1 | 2 => (),
            n => {
                self.operand_stack.swap(n - 1, n - 3);
                self.operand_stack.swap(n - 1, n - 2);
            }
        }
    }

    pub(crate) fn rotr(&mut self) {
        match self.operand_stack.len() {
            0 | 1 | 2 => (),
            n => {
                self.operand_stack.swap(n - 1, n - 3);
                self.operand_stack.swap(n - 2, n - 3);
            }
        }
    }

    pub(crate) fn store(&mut self, index: usize, operand: Operand) {
        self.frame_stack.store(index, operand);
    }

    pub(crate) fn swap(&mut self) {
        match self.operand_stack.len() {
            0 | 1 => (),
            n => self.operand_stack.swap(n - 1, n - 2)
        }
    }

    fn next_code(&mut self) -> usize {
        let code = self.code[self.instruction_pointer];

        self.instruction_pointer += 1;

        code
    }
}