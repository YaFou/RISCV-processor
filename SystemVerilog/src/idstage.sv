module idstage (
    input  logic                 clk,
    input  logic                 reset_n,
    input  logic                 enable,
    output logic                 valid,
           riscv_state_if.ID_IN  in,
           riscv_state_if.ID_OUT out,

    output logic [ 4:0] rs1,
    output logic [ 4:0] rs2,
    input  logic [31:0] ex_v_rs1,
    input  logic [31:0] ex_v_rs2
);  // FIXME: rs2 vaut parfois imm à la place de zero
  logic [4:0] rd;
  logic [31:0] imm;
  logic write;
  logic [3:0] alu_op;
  logic alu_src_left;
  logic alu_src_right;
  logic [3:0] memop;
  logic load;
  logic store;
  logic branch;
  logic jal;
  logic jalr;
  logic [4:0] prev_rs1, prev_rs2, decode_rs1, decode_rs2;

  always_ff @(posedge clk) begin
    prev_rs1 <= rs1;
    prev_rs2 <= rs2;
  end

  assign valid = 1;
  always_comb
    if (enable) begin
      rs1 = decode_rs1;
      rs2 = decode_rs2;
    end else begin
      rs1 = prev_rs1;
      rs2 = prev_rs2;
    end

  decode decode (
      .Instr(in.instruction_read),
      .op(alu_op),
      .rs1(decode_rs1),
      .rs2(decode_rs2),
      .rd(rd),
      .write(write),
      .imm(imm),
      .ALUsrc1(alu_src_left),
      .ALUsrc2(alu_src_right),
      .store(store),
      .load(load),
      .memop(memop),
      .branch(branch),
      .jal(jal),
      .jalr(jalr)
  );

  assign out.v_rs1 = ex_v_rs1;
  assign out.v_rs2 = ex_v_rs2;

  always_ff @(posedge clk)
    if (enable) begin
      out.rs1 <= rs1;
      out.rs2 <= rs2;
      out.rd <= rd;
      out.imm <= imm;
      out.write <= write;
      out.alu_op <= alu_op;
      out.alu_src_left <= alu_src_left;
      out.alu_src_right <= alu_src_right;
      out.memop <= memop;
      out.load <= load;
      out.store <= store;
      out.branch <= branch;
      out.jal <= jal;
      out.jalr <= jalr;
      out.instruction_address <= in.instruction_address;
    end
endmodule
