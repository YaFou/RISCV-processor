module registerfile (
    input  logic        clk,
    input  logic [ 4:0] rs1,
    input  logic [ 4:0] rs2,
    input  logic [ 4:0] rd,
    input  logic [31:0] v_rd,
    input  logic        write,
    output logic [31:0] v_rs1,
    output logic [31:0] v_rs2
);
  logic [31:0] registers[31];
  logic [4:0] prev_rs1, prev_rs2;

  always_ff @(posedge clk) begin
    prev_rs1 <= rs1;
    prev_rs2 <= rs2;
  end

  assign v_rs1 = prev_rs1 ? registers[prev_rs1-1] : 0;
  assign v_rs2 = prev_rs2 ? registers[prev_rs2-1] : 0;

  // Écriture synchrone
  always_ff @(posedge clk) if (write && rd) registers[rd-1] <= v_rd;
endmodule
