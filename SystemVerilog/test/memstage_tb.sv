module memstage_tb ();
    logic clk;
    logic reset_n;
    logic enable;
    riscv_state_if in ();
    riscv_state_if out ();
    memory_if dmem ();

    always_ff @(posedge clk) dmem.data_read <= dmem.address;

    memstage memstage (
        .clk(clk),
        .reset_n(reset_n),
        .enable(enable),
        .in(in.MEM_IN),
        .out(out.MEM_OUT),
        .dmem(dmem.DEST)
    );

    always #10ns clk = ~clk;

    initial begin
        clk = 0;
        reset_n = 0;
        enable = 1;
        #50ns @(posedge clk) reset_n = 1;
        in.instruction_address = 0;
        in.memop = 4'b0010;  // LW
        in.load = 1;
        in.store = 0;
        in.alu_out = 64;
        in.rs2_read = -1;
        @(posedge clk) in.instruction_address = 4;
        in.memop = 4'b1111;
        in.load = 0;
        in.store = 0;
        in.alu_out = 32;
        in.rs2_read = -1;
        @(posedge clk) in.instruction_address = 8;
        in.memop = 4'b1001;  // SH
        in.load = 0;
        in.store = 1;
        in.alu_out = 20;
        in.rs2_read = 400;
        @(posedge clk) enable = 0;
        in.instruction_address = 0;
        in.memop = 4'b0010;  // LW
        in.load = 1;
        in.store = 0;
        in.alu_out = 64;
        in.rs2_read = -1;
        @(posedge clk) in.instruction_address = 4;
        in.memop = 4'b1111;
        in.load = 0;
        in.store = 0;
        in.alu_out = 32;
        in.rs2_read = -1;
        @(posedge clk) in.instruction_address = 8;
        in.memop = 4'b1001;  // SH
        in.load = 0;
        in.store = 1;
        in.alu_out = 20;
        in.rs2_read = 400;
    end
endmodule
