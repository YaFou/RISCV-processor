module raminterface_tb ();
    logic [31:0] d_address;
    logic [ 3:0] memop;
    logic [31:0] d_data_read;
    logic        d_write_enable;
    logic [31:0] d_data_write;

    memory_if dmem_if ();

    raminterface raminterface (
        .d_address(d_address),
        .memop(memop),
        .d_data_read(d_data_read),
        .d_write_enable(d_write_enable),
        .d_data_write(d_data_write),
        .dmem(dmem_if)
    );

    initial begin
        d_address = 32'b10010010101010010111001000110111;
        memop = 4'b0000;
        dmem_if.data_read = 32'b10010010101010010111001000110111;
        #10ns;
        d_address = 32'b10010010101010010111001000110111;
        memop = 4'b0100;
        dmem_if.data_read = 32'b10010010101010010111001000110111;
        #10ns;
        d_address = 32'b10010010101010010111001000110111;
        memop = 4'b1000;
        dmem_if.data_read = 32'b10010010101010010111001000110111;
    end
endmodule

