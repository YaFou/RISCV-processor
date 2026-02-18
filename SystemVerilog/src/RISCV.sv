module RISCV (
    input logic clk,
    input logic reset_n,

    // RAM contenant les données
    memory_if.DEST dmem,

    // ROM contenant les instructions
    memory_if.DEST imem
);
  logic if_stage, id_stage, ex_stage, mem_stage, wb_stage;
  logic if_valid, id_valid, ex_valid, mem_valid, wb_valid;
  logic [4:0] rs1;
  logic [4:0] rs2;
  logic [4:0] rd;
  logic write;
  logic freeze;
  logic [31:0] v_rs1;
  logic [31:0] v_rs2;
  logic [31:0] ex_v_rs1;
  logic [31:0] ex_v_rs2;
  logic [31:0] v_rd;

  logic [31:0] alu_out;
  logic absolute_jump;
  logic relative_jump;
  logic [31:0] next;

  riscv_state_if fetched ();
  riscv_state_if decoded ();
  riscv_state_if executed ();
  riscv_state_if mexecuted ();

  controller controller (
      .clk(clk),
      .reset_n(reset_n),
      .jumping(absolute_jump || relative_jump),
      .if_stage(if_stage),
      .id_stage(id_stage),
      .ex_stage(ex_stage),
      .mem_stage(mem_stage),
      .wb_stage(wb_stage)
  );

  registerfile registerfile (
      .clk(clk),
      .rs1(rs1),
      .rs2(rs2),
      .rd(rd),
      .v_rd(v_rd),
      .write(write),
      .v_rs1(v_rs1),
      .v_rs2(v_rs2)
  );

  controldep controldep (
      .enable(ex_stage && !freeze),
      .imm(decoded.imm),
      .alu_out(alu_out),
      .branch(decoded.branch),
      .jal(decoded.jal),
      .jalr(decoded.jalr),
      .absolute_jump(absolute_jump),
      .relative_jump(relative_jump),
      .next(next)
  );

  datadep datadep (
      .clk(clk),
      .enable(ex_stage),
      .freeze(freeze),
      .reset_n(reset_n),
      .ex_rs1(decoded.rs1),
      .ex_rs2(decoded.rs2),
      .ex_rd(decoded.rd),
      .ex_write(decoded.write),
      .ex_load(decoded.load),
      .v_rs1(v_rs1),
      .v_rs2(v_rs2),
      .ex_v_rs1(ex_v_rs1),
      .ex_v_rs2(ex_v_rs2),
      .mem_v_rd(executed.alu_out),
      .wb_v_rd(v_rd)
  );

  ifstage ifstage (
      .clk(clk),
      .reset_n(reset_n),
      .enable(if_stage && !freeze),
      .valid(if_valid),
      .absolute_jump(absolute_jump),
      .relative_jump(relative_jump),
      .next(next),
      .relative_to(decoded.instruction_address),
      .out(fetched.IF_OUT),
      .imem(imem)
  );

  idstage idstage (
      .clk(clk),
      .reset_n(reset_n),
      .enable(id_stage && !freeze),
      .valid(id_valid),
      .in(fetched.ID_IN),
      .out(decoded.ID_OUT),
      .rs1(rs1),
      .rs2(rs2),
      .ex_v_rs1(ex_v_rs1),
      .ex_v_rs2(ex_v_rs2)
  );

  exstage exstage (
      .clk(clk),
      .reset_n(reset_n),
      .enable(ex_stage && !freeze),
      .valid(ex_valid),
      .alu_out(alu_out),
      .in(decoded.EX_IN),
      .out(executed.EX_OUT)
  );

  memstage memstage (
      .clk(clk),
      .reset_n(reset_n),
      .enable(mem_stage),
      .valid(mem_valid),
      .in(executed.MEM_IN),
      .out(mexecuted.MEM_OUT),
      .dmem(dmem)
  );

  wbstage wbstage (
      .clk(clk),
      .reset_n(reset_n),
      .enable(wb_stage),
      .valid(wb_valid),
      .in(mexecuted.WB_IN),
      .rd(rd),
      .write(write),
      .v_rd(v_rd)
  );
endmodule  // RISCV
