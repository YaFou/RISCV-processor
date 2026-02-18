module memorymapper_tb;
    memory_if dmem_if ();
    memory_if ram_if ();
    memory_if gpio_if ();
    memory_if framebuffer_if ();

    memorymapper memorymapper (
        .riscv(dmem_if),
        .ram(ram_if),
        .gpio(gpio_if),
        .framebuffer(framebuffer_if)
    );

    initial begin
        dmem_if.chip_select = 1;
        dmem_if.address = 32'b10010010101010010111001000110111;
        ram_if.data_read = 32'b10010010101010010111001000110111;
        gpio_if.data_read = 32'b00010010101010010111001000110110;
        dmem_if.data_write = 32'b00000010101010010111001011010110;
        dmem_if.write_byte_enable = 4'b0011;
        dmem_if.write_enable = 0;
        gpio_if.read_data_valid = 1;
        #10ns;
        dmem_if.write_enable = 1;
        #10ns;
        dmem_if.address = 32'b00000000000000000000000000110111;
        #10ns;
        dmem_if.address = 32'h01042;
        #10ns;
        dmem_if.address = 32'h02042;
        #10ns;
        dmem_if.address = 32'h04042;
        #10ns;
        dmem_if.address = 32'h08042;
        #10ns;
        dmem_if.address = 32'h10042;
        #10ns;
        dmem_if.address = 32'h20042;
        #10ns;
        dmem_if.address = 32'h40042;
        #10ns;
        dmem_if.address = 32'h80042;
    end
endmodule
