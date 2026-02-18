module RISCV_tb;
    logic clk;
    logic reset_n;

    // RAM contenant les données
    memory_if dmem_if ();
    // ROM contenant les instructions
    memory_if imem_if ();

    RISCV RISCV (
        .clk(clk),
        .reset_n(reset_n),
        .dmem(dmem_if),
        .imem(imem_if)
    );

    always #5ns clk = ~clk;

    initial begin
        clk = 0;
        imem_if.data_read = 32'b10010010101010010111001000110111;  //LUI rd4 -447849
        #10ns;
        imem_if.data_read = 32'b10010010101010010000001001100111;  //JALR
        #10ns;
        imem_if.data_read = 32'b10010010101010010111001001101111;  //JAL
        #10ns;
        imem_if.data_read = 32'b10010010101010010101001001100011;  //BGE
        #10ns;
        imem_if.data_read = 32'b10010010101010010010001000000011;  //LW
        #10ns;
        imem_if.data_read = 32'b10010010101010010100001000010011;  //XORI
        #10ns;
        imem_if.data_read = 32'b10010010101010010100001000110011;  //XOR
    end
endmodule
