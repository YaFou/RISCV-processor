module ifstage_tb ();
    logic clk;
    logic reset_n;
    logic enable;
    riscv_state_if in ();
    riscv_state_if out ();
    memory_if imem ();

    always_ff @(posedge clk) imem.data_read <= imem.address;

    ifstage ifstage (
        .clk(clk),
        .reset_n(reset_n),
        .enable(enable),
        .in(in.IF_IN),
        .out(out.IF_OUT),
        .imem(imem.DEST)
    );

    always #10ns clk = ~clk;

    initial begin
        clk = 0;
        reset_n = 0;
        enable = 0;
        in.instruction_address = 128;
        in.imm = 20;
        in.branch = 0;
        in.jal = 0;
        in.jalr = 0;
        in.alu_out = 0;
        @(posedge clk) @(posedge clk) reset_n = 1;
        @(posedge clk) @(posedge clk) enable = 1;
        @(posedge clk) @(posedge clk) @(posedge clk) reset_n = 0;

        @(posedge clk) @(posedge clk) reset_n = 1;
        @(posedge clk) @(posedge clk) in.branch = 1;
        @(posedge clk) in.branch = 0;
        @(posedge clk) reset_n = 0;

        @(posedge clk) @(posedge clk) reset_n = 1;
        @(posedge clk) @(posedge clk) in.branch = 1;
        in.alu_out = 1;
        @(posedge clk) in.branch = 0;
        @(posedge clk) reset_n = 0;

        @(posedge clk) @(posedge clk) reset_n = 1;
        @(posedge clk) @(posedge clk) in.jal = 1;
        @(posedge clk) in.jal = 0;
        @(posedge clk) reset_n = 0;

        @(posedge clk) @(posedge clk) reset_n = 1;
        @(posedge clk) @(posedge clk) in.jalr = 1;
        in.alu_out = 64;
        @(posedge clk) in.jalr = 0;
        @(posedge clk) reset_n = 0;

        @(posedge clk) @(posedge clk) reset_n = 1;
        enable = 0;
        @(posedge clk) enable = 1;
        @(posedge clk) enable = 0;
        @(posedge clk) @(posedge clk) enable = 1;
        @(posedge clk) enable = 0;
        @(posedge clk) @(posedge clk) @(posedge clk) enable = 1;
        @(posedge clk) @(posedge clk) enable = 0;
        @(posedge clk) @(posedge clk) @(posedge clk) reset_n = 0;
    end
endmodule
