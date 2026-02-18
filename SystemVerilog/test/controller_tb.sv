module controller_tb ();
    logic clk;
    always #10ns clk = ~clk;
    logic rst;
    logic s0;
    logic s1;
    logic s2;
    logic s3;
    logic s4;

    controller ctrl1 (
        .clk(clk),
        .rst(rst),
        .s0(s0),
        .s1(s1),
        .s2(s2),
        .s3(s3),
        .s4(s4)
    );

    initial begin
        clk = 0;
        rst = 1;
        #30ns rst = 0;
        #200ns $finish;
    end
endmodule
