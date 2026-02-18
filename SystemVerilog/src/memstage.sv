module memstage (
    input  logic                  clk,
    input  logic                  reset_n,
    input  logic                  enable,
    output logic                  valid,
           riscv_state_if.MEM_IN  in,
           riscv_state_if.MEM_OUT out,

    memory_if.DEST dmem
);
  assign valid = dmem.read_data_valid;

  raminterface raminterface (
      .clk(clk),
      .chip_select(enable & (in.store | in.load)),
      .d_address(in.alu_out),
      .memop(in.memop),
      .d_data_read(out.data_read),
      .d_data_write(in.v_rs2),
      .d_write_enable(enable & in.store),
      .dmem(dmem)
  );

  always_ff @(posedge clk) begin
    out.instruction_address <= in.instruction_address;
    out.rd <= in.rd;
    out.write <= in.write;
    out.load <= in.load;
    out.jal <= in.jal;
    out.jalr <= in.jalr;
    out.alu_out <= in.alu_out;
  end
endmodule
