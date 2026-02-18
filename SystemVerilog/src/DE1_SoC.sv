module DE1_SoC #(
    parameter int ROM_ADDR_WIDTH = 15,
    parameter int RAM_ADDR_WIDTH = 14
) (
    ///////// clock /////////
    input logic clock_50,

    ///////// hex  /////////
    output logic [6:0] hex0,
    output logic [6:0] hex1,
    output logic [6:0] hex2,
    output logic [6:0] hex3,
    output logic [6:0] hex4,
    output logic [6:0] hex5,

    ///////// key /////////
    input logic [3:0] key,

    ///////// ledr /////////
    output logic [9:0] ledr,

    ///////// sw /////////
    input logic [9:0] sw,

    ///////// VGA  /////////
    output logic       VGA_CLK,
    output logic       VGA_HS,
    output logic       VGA_VS,
    output logic       VGA_BLANK,
    output logic [7:0] VGA_R,
    output logic [7:0] VGA_G,
    output logic [7:0] VGA_B,
    output logic       VGA_SYNC,

    ////////  GPIO  ////////
    inout wire [35:0] gpio_0,
    inout wire [35:0] gpio_1,

    input logic ps2_clk,
    input logic ps2_data
);
  // Génération d'un reset à partir du bouton key[0]
  logic reset_n;
  gene_reset gene_reset (
      .clk(clock_50),
      .key(key[0]),
      .reset_n(reset_n)
  );

  logic [31:0] uptime;
  timer timer (
      .clk(clock_50),
      .uptime(uptime)
  );

  logic [11:0] js0_buttons;
  logic [11:0] js1_buttons;

  logic [7:0] keycode;
  logic keycode_ready;
  logic [127:0] keyboard;

  jscontroller js0 (
      .clk(clock_50),
      .reset_n(reset_n),
      .pad_clock(gpio_0[0]),
      .pad_latch(gpio_0[1]),
      .pad_data(gpio_0[2]),
      .js_buttons(js0_buttons)
  );

  jscontroller js1 (
      .clk(clock_50),
      .reset_n(reset_n),
      .pad_clock(gpio_1[0]),
      .pad_latch(gpio_1[1]),
      .pad_data(gpio_1[2]),
      .js_buttons(js1_buttons)
  );

  // Instantication de la ROM pour les instructions
  memory_if rom_if ();

  rom #(
      .ADDR_WIDTH(ROM_ADDR_WIDTH)
  ) rom (
      .clk(clock_50),
      .addr(rom_if.address[(ROM_ADDR_WIDTH-1)+2:2]),
      .rdata(rom_if.data_read),
      .rdata_valid(rom_if.read_data_valid)
  );

  // Instantication de la RAM pour les données
  memory_if ram_if ();

  ram #(
      .ADDR_WIDTH(RAM_ADDR_WIDTH)
  ) ram (
      .clk(clock_50),
      .raddr(ram_if.address[(RAM_ADDR_WIDTH-1)+2:2]),
      .waddr(ram_if.address[(RAM_ADDR_WIDTH-1)+2:2]),
      .be(ram_if.write_byte_enable),
      .we(ram_if.write_enable),
      .wdata(ram_if.data_write),
      .q(ram_if.data_read),
      .rdata_valid(ram_if.read_data_valid)
  );

  // Instantication du GPIO
  memory_if gpio_if ();

  gpio gpio (
      .clk(clock_50),
      .mem(gpio_if.SRC),
      .hex0(hex0),
      .hex1(hex1),
      .hex2(hex2),
      .hex3(hex3),
      .hex4(hex4),
      .hex5(hex5),
      .ledr(ledr),
      .sw(sw),
      .key(key),
      .timer(uptime),
      .js0(js0_buttons),
      .js1(js1_buttons),
      .keyboard(keyboard)
  );

  memory_if fbuf_rw ();
  memory_if fbuf_ro ();

  framebuffer framebuffer (
      .clk(clock_50),
      .readwrite(fbuf_rw.SRC),
      .readonly(fbuf_ro.SRC)
  );

  // Interface VGA
  vgacontroller vgacontroller (
      .clock_50(clock_50),
      .reset_n(reset_n),
      .VGA_CLK(VGA_CLK),
      .VGA_HS(VGA_HS),
      .VGA_VS(VGA_VS),
      .VGA_BLANK(VGA_BLANK),
      .VGA_R(VGA_R),
      .VGA_G(VGA_G),
      .VGA_B(VGA_B),
      .VGA_SYNC(VGA_SYNC),
      .framebuffer(fbuf_ro.DEST)
  );

  // Instantication des mémoires
  memory_if dmem_if ();

  memorymapper #(
      .RANGE_WIDTH(18)
  ) memorymapper (
      .clk(clock_50),
      .riscv(dmem_if.SRC),
      .ram(ram_if.DEST),
      .gpio(gpio_if.DEST),
      .framebuffer(fbuf_rw.DEST)
  );

  // Instanciation du processeur
  RISCV riscv (
      .clk(clock_50),
      .reset_n(reset_n),
      .dmem(dmem_if.DEST),
      .imem(rom_if.DEST)
  );

  ps2_controller ps2_controller (
      .clk(clock_50),
      .reset_n(reset_n),
      .ps2_clk(ps2_clk),
      .ps2_data(ps2_data),
      .keycode(keycode),
      .keycode_ready(keycode_ready)
  );

  ps2_processor ps2_processor (
      .clk(clock_50),
      .reset_n(reset_n),
      .keycode(keycode),
      .keycode_ready(keycode_ready),
      .keyboard(keyboard)
  );
endmodule
