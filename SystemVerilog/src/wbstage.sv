module wbstage (
    input  logic                clk,
    input  logic                reset_n,
    input  logic                enable,
    output logic                valid,
           riscv_state_if.WB_IN in,

    output logic [ 4:0] rd,
    output logic        write,
    output logic [31:0] v_rd
);
  assign valid = 1;

  always_comb
    if (in.load) v_rd = in.data_read;
    else if (in.jal || in.jalr) v_rd = in.instruction_address + 4;
    else v_rd = in.alu_out;

  assign rd = in.rd;
  assign write = enable & in.write;
endmodule
