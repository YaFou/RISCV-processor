module pc (
    input  logic [31:0] next,
    input  logic        set,
    input  logic        enable,
    input  logic        clk,
    input  logic        reset_n,
    output logic [31:0] IAddr,
    input  logic        absolute_jump,
    input  logic        relative_jump,
    input  logic [31:0] relative_to
);
  logic [31:0] pc;
  always_comb begin
    if (enable && reset_n)
      if (absolute_jump) IAddr = next;
      else if (relative_jump) IAddr = relative_to + next;
      else IAddr = pc + 4;
    else IAddr = pc;
    IAddr = IAddr & ~1;
  end

  always_ff @(posedge clk)
    if (!reset_n) pc <= 0;
    else pc <= IAddr;
endmodule
