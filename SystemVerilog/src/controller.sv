module controller (
    input  logic clk,
    input  logic reset_n,
    output logic if_stage,
    output logic id_stage,
    output logic ex_stage,
    output logic mem_stage,
    output logic wb_stage,
    input  logic jumping
);
  always_ff @(posedge clk) begin
    if (!reset_n) begin
      if_stage  <= 1;
      id_stage  <= 1;
      ex_stage  <= 0;
      mem_stage <= 0;
      wb_stage  <= 0;
    end else begin
      if_stage  <= 1;
      id_stage  <= if_stage;
      ex_stage  <= id_stage && !jumping;
      mem_stage <= ex_stage;
      wb_stage  <= mem_stage;
    end
  end
endmodule
