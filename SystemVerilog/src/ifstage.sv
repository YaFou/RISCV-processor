module ifstage (
    input  logic                        clk,
    input  logic                        reset_n,
    input  logic                        enable,
    output logic                        valid,
    input  logic                        absolute_jump,
    input  logic                        relative_jump,
    input  logic                 [31:0] next,
    input  logic                 [31:0] relative_to,
           riscv_state_if.IF_OUT        out,

    memory_if.DEST imem
);
  assign valid = imem.read_data_valid;

  pc programcounter (
      .clk(clk),
      .reset_n(reset_n),
      .enable(enable),
      .absolute_jump(absolute_jump),
      .relative_jump(relative_jump),
      .relative_to(relative_to),
      .next(next),
      .IAddr(imem.address)
  );

  assign out.instruction_read = imem.data_read;

  always_ff @(posedge clk) if (enable) out.instruction_address <= imem.address;
endmodule
