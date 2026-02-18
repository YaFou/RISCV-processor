module stateholder_tb ();
    logic clk;
    logic reset_n;
    logic hold;
    riscv_state_if in ();
    riscv_state_if out ();

    stateholder stateholder (
        .clk(clk),
        .reset_n(reset_n),
        .hold(hold),
        .in(in.IN),
        .out(out.OUT)
    );

    always #10ns clk = ~clk;

    always #20ns in.instruction_address <= in.instruction_address + 1;

    initial begin
        clk = 1;
        in.instruction_address = 0;
        hold = 0;
        reset_n = 0;
        #40ns reset_n = 1;
        #100ns hold = 1;
        #20ns hold = 0;
        #20ns hold = 1;
        #40ns reset_n = 0;
        #20ns reset_n = 1;
        #100ns hold = 0;
        #10ns hold = 1;
        #10ns hold = 0;
        #40ns hold = 1;
        #20ns hold = 0;
        #20ns hold = 1;
        #40ns reset_n = 0;
        #20ns reset_n = 1;
        #100ns hold = 0;
    end
endmodule

