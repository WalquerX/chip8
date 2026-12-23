use std::{env, fs, process};

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("usage: bit8 <rom.ch8>");
        process::exit(1);
    });

    let rom = fs::read(&path).unwrap_or_else(|e| {
        eprintln!("cannot read {path}: {e}");
        process::exit(1);
    });

    let mut chip8 = Chip8::new();
    chip8.load(&rom);

    // Old programs end with a jump to itself ("stop here").
    // Stop when pc does not change after a step. Stop after 10,000 steps in all cases.
    for _ in 0..10_000 {
        let before = chip8.pc;
        chip8.step();
        if chip8.pc == before {
            break;
        }
    }

    print!("{}", chip8.render());
}

const WIDTH: usize = 64;
const HEIGHT: usize = 32;

pub struct Chip8 {
    memory: [u8; 4096],
    // pc stands for program counter.
    // An address needs 12 bits. 12 bits gives space for 4096 positions. u16 covers it.
    // in other words pc is 16 bits to be able to holde the maximum memory address 0xFFF.
    pc: u16,
    // There are 16 one-byte variables labeled 0-F.
    //
    // A 63FF instruction sets variable 3 to the value FF (V3=FF).
    variable: [u8; 16],
    // "I" is a memory pointer that can be used to specify any location in RAM.
    //
    // An A232  instruction would set I = 0232. I would  then adress memory location 0232.
    i_pointer: u16,
    display: [bool; 64 * 32],
}

impl Chip8 {
    pub fn new() -> Self {
        Chip8 {
            memory: [0; 4096],
            pc: 0x200, // TODO: consider changing the name of this field
            variable: [0; 16],
            i_pointer: 0u16,
            display: [false; 64 * 32]
        }
    }

    pub fn load(&mut self, program: &[u8]) {
        self.memory[0x200..0x200 + program.len()].copy_from_slice(program);
    }

    fn fetch(&mut self) -> Opcode {
        let high = self.memory[self.pc as usize];
        let low = self.memory[self.pc as usize + 1];
        Opcode::from_bytes(high, low)
    }

    pub fn step(&mut self) {
        let opcode = self.fetch();
        self.pc += 2;
        let instruction = decode(opcode);
        self.execute(instruction);
    }

    pub fn execute(&mut self, instruction: Instruction) {
        match instruction {
            Instruction::ClearScreen => {
                self.display = [false; WIDTH * HEIGHT];
            },
            Instruction::SetRegister { x, nn} => {
                self.variable[x as usize] = nn;
            },
            Instruction::SetIndex { nnn } => {
                self.i_pointer = nnn;
            },
            Instruction::AddValueToRegister { x, nn } => {
                // 7XNN wraps at 255 and does not change VF.
                self.variable[x as usize] = self.variable[x as usize].wrapping_add(nn);
            },
            Instruction::JumpTo { nnn } => {
                self.pc = nnn;
            },
            Instruction::Draw { x, y, n } => {
                // The start position wraps. Pixels past the right or bottom edge are clipped.
                let start_x = self.variable[x as usize] as usize % WIDTH;
                let start_y = self.variable[y as usize] as usize % HEIGHT;

                let mut collision = false;

                for r in 0..n as usize {
                    let pixel_y = start_y + r;
                    if pixel_y >= HEIGHT {
                        break;
                    }

                    let sprite = self.memory[self.i_pointer as usize + r];

                    for b in 0..8 {
                        let pixel_x = start_x + b;
                        if pixel_x >= WIDTH {
                            break;
                        }

                        // Bit 7 is the leftmost pixel, so shift bit (7 - b) to the far right.
                        let bit = (sprite >> (7 - b)) & 1;
                        if bit == 1 {
                            if self.toggle_bit(pixel_x, pixel_y) {
                                collision = true;
                            }
                        }
                    }
                }

                self.variable[0xF] = collision as u8;
            }
            _ => panic!(),
        }
    }

    // will print a 8x1 view of display located by (x, y)
    //
    //          |            (Vx, Vy)      8 x 1 pixels wide                     |
    //          |            +--------+                                          |
    //          |            +--------+                                          |
    //
    pub fn display_view(&self, x: u8, y: u8) -> String {
        // display hast  64 bits of wide and 32 bits of high

        let x_max = 64;
        //let y_max = 31;

        // at the first row, x define the index of the bit we try to view.
        // at the second row, x + the max number of x is the index
        // then at the y row, we have x + x_max * y as the index.
        let range_start_index: usize =  x as usize + (x_max as usize * y as usize);
        let range_end_index: usize = range_start_index + 8;

        let range: [bool; 8] = self.display[range_start_index..range_end_index].try_into().expect("slice must have length 8");

        let mut result = String::new();

        for bit in range {
            if bit {result.push_str("#")} else {result.push_str(".")};
        }

        // let display_row = "........";
        result
    }

    pub fn toggle_bit(&mut self, x: usize, y: usize) -> bool {
        let index = x + WIDTH * y;
        let was_on = self.display[index];
        self.display[index] ^= true;
        was_on
    }

    pub fn render(&self) -> String {
        let mut out = String::with_capacity((WIDTH + 1) * HEIGHT);
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                out.push(if self.display[x + WIDTH * y] { '#' } else { '.' });
            }
            out.push('\n');
        }
        out
    }

    pub fn pc(&self) -> u16 {
        self.pc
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

// TODO: change names of instructions. eg. Register, Index, are missleading.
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

        assert_eq!(chip8_instance.variable[0x2], 0x2A);
    }
    
    // Annn: The value of register I is set to nnn. 
    #[test]
    fn op_annn_instruction_works() {
        let mut chip8_instance = Chip8::new();
        // Put the value 248 in register I
        let program = [0xA2, 0x48];
        chip8_instance.load(&program);
        chip8_instance.step();

        assert_eq!(chip8_instance.i_pointer, 0x248);
    }

    // 7XKK: Set Vx = Vx + kk, so adding kk to the value of Vx
    #[test]
    fn op_7xkk_instruction_works() {
        let mut chip8_instance = Chip8::new();
        // add the value 
        let program = [0x60, 0x0C, 0x70, 0x08];
        chip8_instance.load(&program);
        chip8_instance.step();
        chip8_instance.step();

        assert_eq!(chip8_instance.variable[0x0], 0x14);
    }

    // 1NNN: Jump to location nnn.
    #[test]
    fn op_1nnn_instruction_works() {
        let mut chip8_instance = Chip8::new();
        // set program counter to nnn
        let program = [0x12, 0x28];
        chip8_instance.load(&program);
        chip8_instance.step();

        assert_eq!(chip8_instance.pc, 0x228);
    }

    // view on display.
    #[test]
    fn view_display_works() {
        let mut chip8_instance = Chip8::new();
        chip8_instance.display[0x0] = true;
        assert_eq!(chip8_instance.display_view(0, 0), "#.......")
    }

    // toggle display bit.
    #[test]
    fn toggle_display_bit_works() {
        let mut chip8_instance = Chip8::new();
        chip8_instance.toggle_bit(0x0, 0x0);
        assert_eq!(chip8_instance.display_view(0, 0), "#.......")
    }

    // DXYN: draw an N-byte sprite from memory at I, at position (Vx, Vy). Set VF = collision.
    //
    // The display is 64 x 32 pixels. Each pixel is on or off.
    // The ROM holds sprite data: one byte for each line of a sprite, 
    // 8 pixels wide. A sprite is 8 x N, with N from 1 to 15.
    // A big picture is drawn in several sprites.
    //
    // Display: 64 x 32 pixels, in its own buffer. (0, 0) is the top-left corner.
    //
    //   x →     0                                                             63
    //   y 0    +----------------------------------------------------------------+
    //   ↓      |                                                                |
    //          |            (Vx, Vy)                                            |
    //          |            +--------+                                          |
    //          |            | sprite |  8 pixels wide                           |
    //          |            | 8 x N  |  N lines (1 to 15)                       |
    //          |            +--------+                                          |
    //          |                                                                |
    //     31   +----------------------------------------------------------------+
    //
    // The ROM does not hold the display. It holds sprite data:
    // one byte for each line of a sprite. Example: IBM ROM, first strip.
    //
    //   I = 0x22A, N = 15, (Vx, Vy) = (12, 8)
    //
    // Before DXYN, the program must set:
    //   - I:      the address of the first sprite byte
    //   - (Vx, Vy): the coordinate of the top-left corner of the sprite (X and Y are register numbers)
    //
    // The draw uses XOR. A 1 bit flips the pixel, and a 0 bit changes nothing.
    // VF = 0 before the draw. If a pixel goes from on to off, VF = 1 (collision).
    // A game uses VF to detect a hit, for example the ball hits the paddle.
    #[test]
    fn op_dxyn_instruction_works() { 
        let mut chip8_instance = Chip8::new();
        // Draw the first sprite of IBM logo ROM
        let program = [
            0xA2, 0x08, // I = 0x208 (the sprite, after the code)
            0x60, 0x0C, // V0 = 12
            0x61, 0x08, // V1 = 8
            0xD0, 0x1F, // draw 15 lines from I at (V0, V1)
            // sprite: first strip of the IBM logo, 15 bytes, at 0x208
            0xFF, 0x00, 0xFF, 0x00, 0x3C, 0x00, 0x3C, 0x00,
            0x3C, 0x00, 0x3C, 0x00, 0xFF, 0x00, 0xFF,
        ];

        chip8_instance.load(&program);
        chip8_instance.step();
        chip8_instance.step();
        chip8_instance.step();
        chip8_instance.step();

        assert_eq!(chip8_instance.pc, 0x208);
        assert_eq!(chip8_instance.i_pointer, 0x208);
        assert_eq!(chip8_instance.variable[0xF], 0); // empty screen, so no collision

        // row 0: FF at y = 8
        assert!(chip8_instance.display[524]);   // (12, 8) first pixel
        assert!(chip8_instance.display[531]);   // (19, 8) last pixel
        assert!(!chip8_instance.display[532]);  // (20, 8) right of the sprite

        // row 1: 00 at y = 9
        assert!(!chip8_instance.display[588]);  // (12, 9)

        // row 4: 3C at y = 12
        assert!(!chip8_instance.display[781]);  // (13, 12)
        assert!(chip8_instance.display[782]);   // (14, 12)
        assert!(chip8_instance.display[785]);   // (17, 12)
        assert!(!chip8_instance.display[786]);  // (18, 12)
    }
}