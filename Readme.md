# CHIP-8 emulator

A CHIP-8 interpreter written in Rust, built as a study project.

## Status

The emulator runs the IBM logo test ROM (`2-ibm-logo.ch8`) and prints the display in the terminal.

Supported instructions: `00E0`, `1NNN`, `6XNN`, `7XNN`, `ANNN`, `DXYN`.

## Requirements

- Rust (stable) and Cargo

## Run

```sh
cargo run -- tests/roms/1-chip8-logo.ch8
cargo run -- tests/roms/2-ibm-logo.ch8
```

The emulator loads the ROM at `0x200`, runs until the program jumps to itself (or 10,000 steps), then prints the 64 x 32 display. `#` is a pixel on, `.` is a pixel off.

## Test

```sh
cargo test
```

The test ROMs in `tests/roms` come from the [Timendus CHIP-8 test suite](https://github.com/Timendus/chip8-test-suite).

## Notes

### The instruction budget

Each position is 1 byte.
1 byte = 8 bits.

Each address is 12 bits, then you can have up to 2 ^ 12 = 4096 positions, including the position 0.

Each instruction is 2 bytes long. 16 bits. If you try to mention two addresses in one instruction you would need at least 24 bits.
Then the need for a smaller address appears, which is why we need registers (setting aside speed of read). With 16 registers,
you can name a register with 4 bits. Then what can fit in an instruction?

Each instruction is 2 bytes long (16 bits), written as 4 hexadecimal digits.

Field prices inside an instruction:
group 4, register 4, nibble 4, byte 8, address 12.

**Fits**

- group + address (4+12): `1NNN`, jump to NNN
- group + register + byte (4+4+8): `6XNN`, set VX to NN
- group + register + register + nibble (4+4+4+4): `DXYN`, draw N rows at VX, VY

**Does not fit, and the method**

- two addresses (4+12+12): no memory to memory copy. Go through the registers, twice through I.
- register + address (4+4+12 = 20): no direct load. `ANNN` sets I, then load from I.
- a value above 255: use two registers and the carry in VF.

**The general rule**

When an operand does not fit in the instruction, put it in the machine state and do not mention it. The instruction implies it.

- I holds the address for memory and draw instructions.
- VF holds the carry, because there is no space to name a second target.

### Three layers

- Hardware of 1977: 8 bit positions, 4096 bytes, low 512 reserved.
- Author decisions: 2 byte instructions, 16 registers of 1 byte, which digit means what.
- Forced by those decisions: I, VF as flag, the stack (to confirm), the font in low memory, the timers.

### About "sprite"

I was following Cowgod's technical reference. It describes the `DXYN` instruction as drawing a sprite (a rectangle of bits of 8 x n, where n can be up to 15). But the word sprite, if you look it up, means something similar to ghost, because it is trying to convey the idea of a figure floating independent of the background. That is not what happens in the CHIP-8 display. It turns out the name sprite was added later and was not in the original description of what the draw instruction does. The word originally used is pattern.

![CHIP-8 draws the IBM logo strip by strip](docs/ibm_logo_dxyn.gif)

The IBM logo ROM draws the logo with 6 `D01F` instructions, in strips of 8 x 15 pixels. For each strip, "I" holds the address of its first byte, and the draw reads 15 bytes from there (one byte(8 bits) is one row), and V0, V1 give the top-left corner (as a x,y coordinate). Blue pixels are the new strip.

- [RCA COSMAC VIP instruction manual, 1978](https://vintagecomputer.com/rca-cosmac-vip-instruction-manual-1978.html)

## References

- [Guide to making a CHIP-8 emulator](https://tobiasvl.github.io/blog/write-a-chip-8-emulator/)
- [Technical reference](http://devernay.free.fr/hacks/chip8/C8TECH10.HTM)
- [Building a CHIP-8 Emulator C++](https://austinmorlan.com/posts/chip8_emulator/)