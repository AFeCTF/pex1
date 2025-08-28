use std::fmt::Debug;

pub struct Input {
    data: Vec<u8>
}

impl Input {
    pub fn read(&mut self) -> Option<u8> {
        if self.data.len() != 0 {
            Some(self.data.remove(0))
        } else {
            None
        }
    }
    
    fn new(op: u8, a: i16, b: i16) -> Self {
        let mut data = vec![op];
        data.extend(a.to_le_bytes());
        data.extend(b.to_le_bytes());
        Self { data }
    }
}

impl Debug for Input {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.data.len() != 5 {
            write!(f, "[ INVALID(len) ]")?;
        } else {
            match self.data[0] {
                b'+' => write!(f, "[ + ")?,
                b'-' => write!(f, "[ - ")?,
                b'*' => write!(f, "[ * ")?,
                b'/' => write!(f, "[ / ")?,
                _    => {
                    write!(f, "[ INVALID(code) ]")?;
                    return Ok(());
                }
            }
            
            write!(f, "{} {} ]", i16::from_le_bytes([self.data[1], self.data[2]]), i16::from_le_bytes([self.data[3], self.data[4]]))?;
        }
        
        Ok(())
    }
}

pub struct Output {
    data: Vec<u8>
}

impl Output {
    pub fn new() -> Self {
        Self { data: vec![] }
    }
    
    pub fn write(&mut self, data: u8) {
        self.data.push(data);
    } 
}

impl Debug for Output {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.data.len() != 2 {
            write!(f, "[ INVALID(len) ]")?;
        } else {
            write!(f, "[ {} ]", i16::from_le_bytes([self.data[0], self.data[1]]))?;
        }
        
        Ok(())
    }
}

pub fn run(transaction: fn(Input, &mut Output) -> ()) {
    let input = Input::new(b'*', 2, 3);
    println!("input: {:?}", input);
    let mut output = Output::new();
    transaction(input, &mut output);
    println!("output: {:?}", output);
}