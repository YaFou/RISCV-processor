module DE1_SoC_tb ();
    logic clk;
    logic [6:0] hex0;
    logic [6:0] hex1;
    logic [6:0] hex2;
    logic [6:0] hex3;
    logic [6:0] hex4;
    logic [6:0] hex5;
    logic [9:0] ledr;
    logic [3:0] key;
    logic [9:0] sw;

    DE1_SoC DE1_SoC (
        .clock_50(clk),
        .hex0(hex0),
        .hex1(hex1),
        .hex2(hex2),
        .hex3(hex3),
        .hex4(hex4),
        .hex5(hex5),
        .ledr(ledr),
        .key(key),
        .sw(sw)
    );

    always #10ns clk = ~clk;

    initial begin
        clk = 0;
        sw  = 10'h000;
        key = 4'he;
        #20ns key = 4'hf;
    end
endmodule
