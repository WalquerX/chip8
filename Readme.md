Notes:
## the instruction budget

Each position is 1 byte. 
1 byte = 8 bits.

Each address is 12 bits, then you can have up to 2 ^ 12 = 4096 positions, including the position 0.

Each instruction is 2 bytes long. 16 bites. If you try to mention two addresses in one instruction you would need at least 24 bits.
Then the need for a smaller address appear, which why we need registers (setting aside speed of read). With 16 registers,
you can name a register with 4 bits. Then what can fit in an instruction?

Each instruction is 2 bytes long (16 bits), written as 4 hexadecimal digits.

Field prices inside an instruction
group 4, register 4, nibble 4, byte 8, address 12.

Fits

group + address (4+12) — 1NNN, jump to NNN
group + register + byte (4+4+8) — 6XNN, set VX to NN
group + register + register + nibble (4+4+4+4) — DXYN, draw N rows at VX, VY

Does not fit, and the method

two addresses (4+12+12) — no memory to memory copy. Go through the registers, twice through I.
register + address (4+4+12 = 20) — no direct load. ANNN sets I, then load from I.
a value above 255 — use two registers and the carry in VF.

The general rule
When an operand does not fit in the instruction, put it in the machine state and do not mention it. The instruction implies it.

I holds the address for memory and draw instructions.
VF holds the carry, because there is no space to name a second target.

Three layers

Hardware of 1977: 8 bit positions, 4096 bytes, low 512 reserved.
Author decisions: 2 byte instructions, 16 registers of 1 byte, which digit means what.
Forced by those decisions: I, VF as flag, the stack??, the font in low memory, the timers.

References:

- [Guide to making a CHIP-8 emulator](https://tobiasvl.github.io/blog/write-a-chip-8-emulator/)
- [Tecnical reference](http://devernay.free.fr/hacks/chip8/C8TECH10.HTM)
- [Building a CHIP-8 Emulator C++](https://austinmorlan.com/posts/chip8_emulator/)

About "sprite":

- I was following the Cowgod's technical reference. It describes the Dxyn instructions as drawing a sprite (a rectangle of bits of 8 x n, where n can be up to 15). But the word sprite, if you look it up, means something similar to ghost, because it trying to convey the idea of a figure floating independent of the background. That is not what happens in the chip8 display. It turns out, the denomination sprite was added later and was not in the original description of what the draw instruction does. The work originally used is pattern.

- [rca cosmac vip instruction manual 1978](https://vintagecomputer.com/rca-cosmac-vip-instruction-manual-1978.html)