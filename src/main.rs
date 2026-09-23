
pub struct Chip8 {
    memory: [u8; 4096],
    // An address needs 12 bits. 12 bits gives space for 4096 positions. u16 covers it. 
    pc: u16, 
}

impl Chip8 {
    pub fn new() -> Self {
        Chip8 {
            memory: [0; 4096],
            pc: 0x200,
        }
    }

    pub fn load(&mut self, program: &[u8]) {
        self.memory[0x200..0x200 + program.len()].copy_from_slice(program);
    }

    pub fn fetch(&self) -> u16 {
        let high = self.memory[self.pc as usize] as u16;
        let low = self.memory[self.pc as usize + 1] as u16;
        // casting a u8 into a u16 left us with something like 0000 0000 XXXX XXXX
        // and the shift convert it to XXXX XXXX 0000 0000
        (high << 8) | low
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
        assert_eq!(first_instruction, 0xA22A);
    }

    #[test]
    fn fetch_reads_at_pc() {
        let mut chip8_instance = Chip8::new();
        let program = [0xA2, 0x2A, 0x60, 0x0C];
        chip8_instance.load(&program);
        chip8_instance.pc = 0x202;
        assert_eq!(chip8_instance.fetch(), 0x600C);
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
}
