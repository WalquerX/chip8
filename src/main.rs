
pub struct Chip8 {
    memory: [u8; 4096],
    // pc stands for program counter.
    // An address needs 12 bits. 12 bits gives space for 4096 positions. u16 covers it.
    // in other words pc is 16 bits to be able to holde the maximum memory address 0xFFF.
    pc: u16,
    register: [u8; 16],
}

impl Chip8 {
    pub fn new() -> Self {
        Chip8 {
            memory: [0; 4096],
            pc: 0x200,
            register: [0; 16],
        }
    }

    pub fn load(&mut self, program: &[u8]) {
        self.memory[0x200..0x200 + program.len()].copy_from_slice(program);
    }

    // pub fn fetch(&self) -> u16 {
    //     let high = self.memory[self.pc as usize] as u16;
    //     let low = self.memory[self.pc as usize + 1] as u16;
    //     // casting a u8 into a u16 left us with something like 0000 0000 XXXX XXXX
    //     // and the shift convert it to XXXX XXXX 0000 0000
    //     (high << 8) | low
    // }

    fn fetch(&self) -> Opcode {
        let high = self.memory[self.pc as usize];
        let low = self.memory[self.pc as usize + 1];
        // casting a u8 into a u16 left us with something like 0000 0000 XXXX XXXX
        // and the shift convert it to XXXX XXXX 0000 0000
        // (high << 8) | low
        Opcode::from_bytes(high, low)
    }

    pub fn step(&mut self) {
        let opcode = self.fetch();
        let instruction = decode(opcode);
        self.execute(instruction);
    }

    //     pub fn step(&mut self) -> i32 {
    //     // Over to you to implement `step`!
    //     let current_opcode = self.mem[self.pc];
    //     println!("{current_opcode}");
    //     if current_opcode == 0 {
    //         return 256;
    //     }
    //     self.pc = self.pc + 1;
    //     return 1;
    //     //self.mem.first().unwrap();
    // }

    pub fn execute(&mut self, instruction: Instruction) {
        match instruction {
            Instruction::SetRegister { x, nn} => {
                self.register[x as usize] = nn;
            },
            // Instruction::SetIndex { nnn:_ } => {},
            _ => panic!(),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Instruction {
    ClearScreen, // 00E0
    JumpTo { nnn: u16 }, // 1NNN
    SetRegister { x: u8, nn: u8 }, // 6XNN
    AddValueToRegister { x: u8, nn: u8 }, // 7XNN
    SetIndex { nnn: u16 }, // ANNN
    Draw { x: u8, y: u8, n: u8 }, // DXYN
    Unknown(u16),
}

fn decode( instruction: Opcode) -> Instruction {
    let group = instruction.group();
    match group {
        0x0 => match instruction.0 {
            0x00E0 => Instruction::ClearScreen,
            _ => Instruction::Unknown(instruction.0),
        },
        0x1 => Instruction::JumpTo { nnn: instruction.nnn()},
        0x6 => Instruction::SetRegister { x: instruction.x(), nn: instruction.nn()},
        0x7 => Instruction::AddValueToRegister { x: instruction.x(), nn: instruction.nn()},
        0xA => Instruction::SetIndex { nnn: instruction.nnn() },
        0xD => Instruction::Draw { x: instruction.x(), y: instruction.y(), n: instruction.n()},
        _ => Instruction::Unknown(instruction.0),
    }
}

#[derive(PartialEq, Debug)]
struct Opcode(u16);

impl Opcode {

    fn from_bytes(first_byte: u8, second_byte: u8) -> Opcode {
        Opcode(u16::from_be_bytes([first_byte, second_byte]))
    }

    fn x(&self) -> u8 {
        ((self.0 & 0x0F00) >> 8) as u8
    }

    fn y(&self) -> u8 {
        ((self.0 & 0x00F0) >> 4) as u8
    }

    fn n(&self) -> u8 {
        (self.0 & 0x000F) as u8
    }

    fn nn(&self) -> u8 {
        (self.0 & 0x00FF) as u8
    }

    fn nnn(&self) -> u16 {
        self.0 & 0x0FFF
    }

    fn group(&self) -> u16{
        self.0 >> 12
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_works() {
        let chip8_instance = Chip8::new();
        assert_eq!(chip8_instance.memory[0], 0u8);
        assert_eq!(chip8_instance.pc, 0x200);
    }

    #[test]
    fn test_load() {
        let mut chip8_instance = Chip8::new();
        let program = [0xDE, 0xAD, 0xBE, 0xEF];
        chip8_instance.load(&program);
        // load is placing the program in memory starting from 0x200
        assert_eq!(chip8_instance.memory[0x200], program[0]);
        assert_eq!(chip8_instance.memory[0x201], program[1]);
        assert_eq!(chip8_instance.memory[0x202], program[2]);
        assert_eq!(chip8_instance.memory[0x203], program[3]);

        // load it is not writing below the program space
        assert_eq!(chip8_instance.memory[0x1FF], 0u8);
    }

    #[test]
    fn fetch_works() {
        let mut chip8_instance = Chip8::new();
        let program = [0xA2, 0x2A];
        chip8_instance.load(&program);
        let first_instruction = chip8_instance.fetch();
        assert_eq!(first_instruction.0, 0xA22A);
    }

    #[test]
    fn fetch_reads_at_pc() {
        let mut chip8_instance = Chip8::new();
        let program = [0xA2, 0x2A, 0x60, 0x0C];
        chip8_instance.load(&program);
        chip8_instance.pc = 0x202;
        let first_instruction = chip8_instance.fetch();
        assert_eq!(first_instruction.0, 0x600C);
    }

    #[test]
    fn fetch_does_not_change_the_machine() {
        let mut chip8_instance = Chip8::new();
        chip8_instance.load(&[0xA2, 0x2A]);
        let first = chip8_instance.fetch();
        let second = chip8_instance.fetch();
        assert_eq!(first, second);
        assert_eq!(chip8_instance.pc, 0x200);
    }

    #[test]
    fn decode_works() {
        assert_eq!(decode(Opcode(0x00E0)), Instruction::ClearScreen);
        assert_eq!(decode(Opcode(0x1228)), Instruction::JumpTo { nnn: 0x228 });
        assert_eq!(decode(Opcode(0x6A12)), Instruction::SetRegister { x: 0xA, nn: 0x12 });
        assert_eq!(decode(Opcode(0x7301)), Instruction::AddValueToRegister { x: 0x3, nn: 0x01 });
        assert_eq!(decode(Opcode(0xA22A)), Instruction::SetIndex { nnn: 0x22A });
        assert_eq!(decode(Opcode(0xD01F)), Instruction::Draw { x: 0x0, y: 0x1, n: 0xF });
        assert_eq!(decode(Opcode(0x0000)), Instruction::Unknown(0x0000));
    }

    #[test]
    fn opcode_constructor_works() {

        let opcode = Opcode::from_bytes(0x6A, 0x42);

        assert_eq!(opcode.x(), 0xA);
        assert_eq!(opcode.nn(), 0x42);
    }

    // 6xkk: puts the value nn into the register Vx.
    #[test]
    fn op_6xkk_instruction_works() {
        let mut chip8_instance = Chip8::new();
        // Put the value 2A in register 2
        let program = [0x62, 0x2A];
        chip8_instance.load(&program);
        chip8_instance.step();

        assert_eq!(chip8_instance.register[0x2], 0x2A);
    }
}