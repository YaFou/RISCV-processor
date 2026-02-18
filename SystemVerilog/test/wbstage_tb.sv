module wbstage_tb ();
    logic clk;
    logic reset_n;
    logic enable;
    riscv_state_if in ();
    riscv_state_if out ();
    logic [ 4:0] rd;
    logic [31:0] v_rd;

    wbstage wbstage (
        .clk(clk),
        .reset_n(reset_n),
        .enable(enable),
        .in(in.WB_IN),
        .out(out.WB_OUT),
        .rd(rd),
        .v_rd(v_rd)
    );

    always #10ns clk = ~clk;

    initial begin
        clk = 0;
        reset_n = 0;
        enable = 1;
        #50ns @(posedge clk) reset_n = 1;
        in.instruction_address = 0;
        in.rd = 2;
        in.write = 0;
        in.load = 0;
        in.alu_out = 0;
        in.data_read = 0;
        in.jal = 0;
        in.jalr = 0;
        @(posedge clk) in.instruction_address = 4;
        in.rd = 5;
        in.write = 1;
        in.load = 0;
        in.alu_out = 42;
        in.data_read = 0;
        in.jal = 0;
        in.jalr = 0;
        @(posedge clk) in.instruction_address = 8;
        in.rd = 7;
        in.write = 1;
        in.load = 1;
        in.alu_out = 0;
        in.data_read = 42;
        in.jal = 0;
        in.jalr = 0;
        @(posedge clk) in.instruction_address = 12;
        in.rd = 13;
        in.write = 1;
        in.load = 0;
        in.alu_out = 0;
        in.data_read = 0;
        in.jal = 1;
        in.jalr = 0;
        @(posedge clk) enable = 0;
        in.instruction_address = 0;
        in.rd = 2;
        in.write = 0;
        in.load = 0;
        in.alu_out = 0;
        in.data_read = 0;
        in.jal = 0;
        in.jalr = 0;
        @(posedge clk) in.instruction_address = 4;
        in.rd = 5;
        in.write = 1;
        in.load = 0;
        in.alu_out = 42;
        in.data_read = 0;
        in.jal = 0;
        in.jalr = 0;
        @(posedge clk) in.instruction_address = 8;
        in.rd = 7;
        in.write = 1;
        in.load = 1;
        in.alu_out = 0;
        in.data_read = 42;
        in.jal = 0;
        in.jalr = 0;
        @(posedge clk) in.instruction_address = 12;
        in.rd = 13;
        in.write = 1;
        in.load = 0;
        in.alu_out = 0;
        in.data_read = 0;
        in.jal = 1;
        in.jalr = 0;
    end
endmodule
