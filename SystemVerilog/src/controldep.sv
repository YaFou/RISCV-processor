module controldep (
    input logic enable,
    input logic [31:0] imm,
    input logic [31:0] alu_out,
    input logic branch,
    input logic jal,
    input logic jalr,

    output logic absolute_jump,
    output logic relative_jump,
    output logic [31:0] next
);
  always_comb begin
    absolute_jump = 0;
    relative_jump = 0;
    next = imm;

    if (enable && branch) begin
      relative_jump = alu_out[0];
    end

    if (enable && jal) begin
      relative_jump = 1;
    end

    if (enable && jalr) begin
      absolute_jump = 1;
      next = alu_out;
    end
  end
endmodule
