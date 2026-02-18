# RISC-V processor

This project implements a RISC-V processor in SystemVerilog with the base
extension RV32I. It was by a group of four students in embedded systems.

The processor was synthetized on a DE1-SoC FPGA and connected to a bunch of
devices such as a PS/2 and VGA ports and GPIOs.

> The repository was stripped from few files because they were not written by us.

## Structure

The repository has multiple projects inside it.
- [assembler](assembler) implements a very simple RISC-V assembler.
- [demos](demos) contains a lot of project written in Rust that can be executed
on the processor. It includes a Connect 4, the Game of Life, a memory, the snake
snake game and an editor that can be used using a keyboard.
- [SystemVerilog](SystemVerilog) contains the code of the RISC-V processor
including tests and simulation files.
- [logic-diagrams](logic-diagrams) contains figures of the processor.

## License

The code is licensed under the GNU General Public License 3.0. See details
[here](LICENSE.md).
