module timer_tb;
    logic clk;
    logic uptime;
    timer timer(.clk(clk), .uptime(uptime));

    always #10ns clk = ~clk;

    initial begin
        clk = 0;
    end
endmodule
