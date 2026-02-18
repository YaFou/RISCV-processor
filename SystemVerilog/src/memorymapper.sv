module memorymapper #(
    // 2^RANGE_WIDTH mots par plage d'adresses
    parameter int RANGE_WIDTH = 15
) (
    input logic clk,
    memory_if.SRC riscv,
    memory_if.DEST ram,
    memory_if.DEST gpio,
    memory_if.DEST framebuffer
);
  logic [31:0] last_address;

  always_ff @(posedge clk) last_address <= riscv.address;

  always_comb begin
    ram.chip_select = 0;
    ram.address = riscv.address[RANGE_WIDTH-1+2:0];
    ram.data_write = riscv.data_write;
    ram.write_enable = 0;
    ram.write_byte_enable = riscv.write_byte_enable;

    gpio.chip_select = 0;
    gpio.address = riscv.address[RANGE_WIDTH-1+2:0];
    gpio.data_write = riscv.data_write;
    gpio.write_enable = 0;
    gpio.write_byte_enable = riscv.write_byte_enable;

    framebuffer.chip_select = 0;
    framebuffer.address = riscv.address[RANGE_WIDTH-1+2:0];
    framebuffer.data_write = riscv.data_write;
    framebuffer.write_enable = 0;
    framebuffer.write_byte_enable = riscv.write_byte_enable;

    case (riscv.address[31:RANGE_WIDTH+2])
      0: begin
        ram.chip_select = riscv.chip_select;
        riscv.data_read = ram.data_read;
        riscv.read_data_valid = ram.read_data_valid;
        ram.write_enable = riscv.write_enable;
      end
      1: begin
        gpio.chip_select = riscv.chip_select;
        riscv.data_read = gpio.data_read;
        riscv.read_data_valid = gpio.read_data_valid;
        gpio.write_enable = riscv.write_enable;
      end
      2: begin
        framebuffer.chip_select = riscv.chip_select;
        riscv.data_read = framebuffer.data_read;
        riscv.read_data_valid = framebuffer.read_data_valid;
        framebuffer.write_enable = riscv.write_enable;
      end
      default: begin
        riscv.data_read = 0;
        riscv.read_data_valid = 1;
      end
    endcase

    case (last_address[31:RANGE_WIDTH+2])
      0:       riscv.data_read = ram.data_read;
      1:       riscv.data_read = gpio.data_read;
      2:       riscv.data_read = framebuffer.data_read;
      default: riscv.data_read = 0;
    endcase
  end
endmodule
