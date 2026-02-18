use std::process::{Child, ChildStdout, Command, Stdio};
use std::io::{self, Bytes, Read, Write};

pub struct ModelSim {
    cmd: Child,
    stdout: Bytes<ChildStdout>,
    buf: Vec<char>,
}

impl ModelSim {
    pub fn new() -> io::Result<ModelSim> {
        let mut cmd = Command::new("vsim")
            .arg("-c")
            .arg("-t")
            .arg("10ns")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let stdout = cmd.stdout.take().unwrap().bytes();
        Ok(ModelSim {
            cmd,
            stdout,
            buf: vec![],
        })
    }

    pub fn send(&mut self, msg: String) -> io::Result<()> {
        match &mut self.cmd.stdin {
            Some(stdin) => {
                stdin.write(msg.as_bytes())?;
                stdin.write(b"\r\n")?;
                stdin.flush()?;
            },
            None => return Err(io::Error::new(io::ErrorKind::NotFound, "Stdin not found")),
        }

        Ok(())
    }

    pub fn receive(&mut self) -> Result<u32, io::Error> {
        while let Some(b) = self.stdout.next() {
            let mut next = b? as char;
            if next == 'x' || next == 'X' {
                next = '0'
            }
            if next == '\n' {
                let buf = self.buf.clone();
                self.buf.clear();
                if buf.len() < 3 {
                    continue;
                }
                if buf[0] != '#' || buf[1] != ' ' {
                    continue;
                } 
                match u32::from_str_radix(&buf.get(2..).unwrap_or_default().iter().collect::<String>(), 16) {
                    Ok(number) => return Ok(number),
                    Err(_) => continue,
                }
            }
            self.buf.push(next);
        }

        Err(io::Error::new(io::ErrorKind::UnexpectedEof, "Could not receive number before EOF"))
    }

    pub fn receive_mem<const N: usize>(&mut self) -> Result<[u8; N], io::Error> {
        let mut ret = [0; N];

        for i in 0..N {
            ret[i] = self.receive()? as u8;
        }

        Ok(ret)
    }

    pub fn execute<T>(&mut self, cmd: T) -> io::Result<u32> where T: ModelSimCommand {
        self.send(cmd.cmd_str())?;

        if cmd.outputs() {
            Ok(self.receive()?)
        } else {
            Ok(0)
        }
    }

    pub fn init(&mut self) -> io::Result<()> {
        self.execute(Cd("../SystemVerilog"))?;
        self.execute(VSim("DE1_SoC_tb"))?;
        self.execute(Run(100))?;
        self.execute(Examine("/DE1_SoC_tb/clk"))?;
        Ok(())
    }

    pub fn step(&mut self, dt: usize) -> io::Result<()> {
        self.execute(Run(dt))?;
        Ok(())
    }
}

impl Drop for ModelSim {
    fn drop(&mut self) {
        self.execute(Quit).unwrap();
        self.cmd.wait().unwrap();
    }
}

pub trait ModelSimCommand {
    fn cmd_str(&self) -> String;
    fn outputs(&self) -> bool;
}

pub struct Cd(pub &'static str);
impl ModelSimCommand for Cd {
    fn cmd_str(&self) -> String {
        format!("cd {}", self.0)
    }
    
    fn outputs(&self) -> bool {
        false
    }
}

pub struct VSim(pub &'static str);
impl ModelSimCommand for VSim {
    fn cmd_str(&self) -> String {
        format!("vsim {}", self.0)
    }
    
    fn outputs(&self) -> bool {
        false
    }
}

pub struct Run(pub usize);
impl ModelSimCommand for Run {
    fn cmd_str(&self) -> String {
        format!("run {}ns", self.0)
    }
    
    fn outputs(&self) -> bool {
        false
    }
}

pub struct Examine(pub &'static str);
impl ModelSimCommand for Examine {
    fn cmd_str(&self) -> String {
        format!("examine -radix hex {}", self.0)
    }

    fn outputs(&self) -> bool {
        true
    }
}

pub struct Change(pub &'static str, pub u32);
impl ModelSimCommand for Change {
    fn cmd_str(&self) -> String {
        format!("change {} {:b}", self.0, self.1)
    }

    fn outputs(&self) -> bool {
        false
    }
}

struct Quit;
impl ModelSimCommand for Quit {
    fn cmd_str(&self) -> String {
        format!("quit")
    }

    fn outputs(&self) -> bool {
        false
    }
}

pub struct DisplayMem(pub &'static str, pub u32, pub u32);
impl ModelSimCommand for DisplayMem {
    fn cmd_str(&self) -> String {
        format!("mem display -noaddress -dataradix hex -wordsperline 1 -startaddress {} -endaddress {} {}", self.1, self.2, self.0)
    }

    fn outputs(&self) -> bool {
        false
    }
}
