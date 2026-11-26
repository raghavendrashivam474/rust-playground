use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum OpCode {
    Push(f64),
    Load(String),
    Store(String),
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Print,
}

pub struct VM {
    stack: Vec<f64>,
    pub globals: HashMap<String, f64>,
}

impl VM {
    pub fn new() -> Self {
        Self {
            stack: Vec::with_capacity(256),
            globals: HashMap::new(),
        }
    }

    pub fn execute(&mut self, bytecode: &[OpCode]) -> Result<Option<f64>, String> {
        self.stack.clear();

        for op in bytecode {
            match op {
                OpCode::Push(val) => self.stack.push(*val),
                OpCode::Load(name) => {
                    let val = self
                        .globals
                        .get(name)
                        .copied()
                        .ok_or_else(|| format!("Undefined variable '{}'", name))?;
                    self.stack.push(val);
                }
                OpCode::Store(name) => {
                    let val = self.stack.pop().ok_or("Stack underflow on assignment")?;
                    self.globals.insert(name.clone(), val);
                    self.stack.push(val);
                }
                OpCode::Add => self.binary_op(|a, b| a + b)?,
                OpCode::Sub => self.binary_op(|a, b| a - b)?,
                OpCode::Mul => self.binary_op(|a, b| a * b)?,
                OpCode::Div => {
                    let b = self.stack.pop().ok_or("Stack underflow")?;
                    let a = self.stack.pop().ok_or("Stack underflow")?;
                    if b == 0.0 {
                        return Err("Runtime Error: Division by zero".into());
                    }
                    self.stack.push(a / b);
                }
                OpCode::Pow => self.binary_op(|a, b| a.powf(b))?,
                OpCode::Print => {
                    let val = self.stack.last().ok_or("Nothing to print")?;
                    println!("  >> {}", val);
                }
            }
        }

        Ok(self.stack.pop())
    }

    fn binary_op<F: Fn(f64, f64) -> f64>(&mut self, f: F) -> Result<(), String> {
        let b = self.stack.pop().ok_or("Stack underflow")?;
        let a = self.stack.pop().ok_or("Stack underflow")?;
        self.stack.push(f(a, b));
        Ok(())
    }
}
