module exstage (
    input  logic                        clk,
    input  logic                        reset_n,
    input  logic                        enable,
    output logic                        valid,
    output logic                 [31:0] alu_out,
           riscv_state_if.EX_IN         in,
           riscv_state_if.EX_OUT        out
);
  logic [31:0] alu_left;
  logic [31:0] alu_right;

  assign valid = 1;

  always_comb
    if (in.alu_src_left) alu_left = in.v_rs1;
    else alu_left = in.instruction_address;

  always_comb
    if (in.alu_src_right) alu_right = in.v_rs2;
    else alu_right = in.imm;

  alu alu (
      .left(alu_left),
      .right(alu_right),
      .op(in.alu_op),
      .res(alu_out)
  );

  always_ff @(posedge clk)
    if (enable) begin
      out.instruction_address <= in.instruction_address;
      out.rd <= in.rd;
      out.write <= in.write;
      out.memop <= in.memop;
      out.load <= in.load;
      out.store <= in.store;
      out.jal <= in.jal;
      out.jalr <= in.jalr;
      out.v_rs2 <= in.v_rs2;
      out.alu_out <= alu_out;
    end
endmodule
