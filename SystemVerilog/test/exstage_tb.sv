module exstage_tb ();
    logic clk;
    logic reset_n;
    logic enable;
    riscv_state_if in ();
    riscv_state_if out ();

    exstage exstage (
        .clk(clk),
        .reset_n(reset_n),
        .enable(enable),
        .in(in.EX_IN),
        .out(out.EX_OUT)
    );

    always #10ns clk = ~clk;

    initial begin
        clk = 0;
        reset_n = 0;
        enable = 1;
        #50ns @(posedge clk) reset_n = 1;
        in.instruction_address = 0;
        in.alu_op = 1;
        in.alu_src_left = 1;
        in.alu_src_right = 1;
        in.rs1_read = 5;
        in.rs2_read = 15;
        @(posedge clk) in.instruction_address = 4;
        in.alu_src_left = 1;
        in.alu_src_right = 0;
        in.rs1_read = 5;
        in.imm = 25;
        @(posedge clk) in.instruction_address = 8;
        in.alu_src_left = 0;
        in.alu_src_right = 1;
        in.rs2_read = 12;
    end
endmodule
