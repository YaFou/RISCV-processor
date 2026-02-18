module datadep (
    input  logic clk,
    input  logic enable,
    input  logic reset_n,
    output logic freeze,

    input logic [4:0] ex_rs1,
    input logic [4:0] ex_rs2,
    input logic [4:0] ex_rd,
    input logic ex_write,
    input logic ex_load,

    input logic [31:0] v_rs1,
    input logic [31:0] v_rs2,

    output logic [31:0] ex_v_rs1,
    output logic [31:0] ex_v_rs2,

    input logic [31:0] mem_v_rd,
    input logic [31:0] wb_v_rd
);
  logic [4:0] mem_rd, wb_rd;
  logic mem_write, wb_write;
  logic mem_load;
  logic prev_freeze;

  always_ff @(posedge clk)
    if (!reset_n) prev_freeze <= 0;
    else begin
      if (!freeze && enable) begin
        mem_rd <= ex_rd;
        mem_write <= ex_write;
        mem_load <= ex_load;
      end else mem_rd <= 0;

      wb_rd <= mem_rd;
      wb_write <= mem_write;
      prev_freeze <= freeze;
    end

  always_comb begin
    freeze = 0;

    if (ex_rs1 != 0 && ex_rs1 == mem_rd && mem_load) freeze = !prev_freeze;
    if (ex_rs1 != 0 && ex_rs1 == mem_rd && mem_write) ex_v_rs1 = mem_v_rd;
    else if (ex_rs1 != 0 && ex_rs1 == wb_rd) ex_v_rs1 = wb_v_rd;
    else ex_v_rs1 = v_rs1;

    if (ex_rs2 != 0 && ex_rs2 == mem_rd && mem_load) freeze = !prev_freeze;
    if (ex_rs2 != 0 && ex_rs2 == mem_rd && mem_write) ex_v_rs2 = mem_v_rd;
    else if (ex_rs2 != 0 && ex_rs2 == wb_rd) ex_v_rs2 = wb_v_rd;
    else ex_v_rs2 = v_rs2;
  end
endmodule
