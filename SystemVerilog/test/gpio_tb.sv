module gpio_tb;
    logic clk;
    logic [6:0] hex0, hex1, hex2, hex3, hex4, hex5;
    logic [9:0] ledr, sw;
    logic [3:0] key;

    memory_if gpio_if ();

    gpio gpio (
        .clk(clk),
        .mem(gpio_if),
        .hex0(hex0),
        .hex1(hex1),
        .hex2(hex2),
        .hex3(hex3),
        .hex4(hex4),
        .hex5(hex5),
        .ledr(ledr),
        .sw(sw),
        .key(key)
    );

    always #5ns clk = ~clk;

    initial begin
        clk = 0;
        gpio_if.chip_select = 1;
        gpio_if.address = 0;
        gpio_if.data_write = 0;
        gpio_if.write_enable = 1;
        gpio_if.write_byte_enable = 4'b1111;
        sw = 0;
        key = 0;
        #10ns gpio_if.address = 4;
        #10ns gpio_if.address = 8;
        gpio_if.write_enable = 0;
        #10ns sw = 10'b0100110111;
        #10ns key = 4'b0110;
        #10ns gpio_if.address = 0;
        gpio_if.data_write = 32'h0000007f;
        gpio_if.write_byte_enable = 4'b0001;
        gpio_if.write_enable = 1;
        #10ns gpio_if.data_write = 32'h00410000;
        gpio_if.write_byte_enable = 4'b0101;
        #10ns gpio_if.write_enable = 0;
        gpio_if.address = 0;
        #10ns gpio_if.address = 4;
        #10ns gpio_if.address = 8;
    end
endmodule
