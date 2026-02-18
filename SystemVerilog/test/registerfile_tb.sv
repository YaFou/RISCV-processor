module registerfile_tb ();
    logic clk;
    logic write;
    logic [4:0] rs1;
    logic [4:0] rs2;
    logic [4:0] rd;
    logic [31:0] v_rs1;
    logic [31:0] v_rs2;
    logic [31:0] v_rd;

    registerfile registerfile1 (
        .clk(clk),
        .rs1(rs1),
        .rs2(rs2),
        .rd(rd),
        .write(write),
        .v_rd(v_rd),
        .v_rs1(v_rs1),
        .v_rs2(v_rs2)
    );

    always #5ns clk = ~clk;

    initial begin
        clk = 0;
        write = 0;
        rs1 = 31;
        rs2 = 0;
        rd = 0;
        v_rd = 42;
        #10ns;
        write = 1;
        #10ns;
        rd = 31;
        #10ns;
        rd   = 1;
        v_rd = -42;
        #10ns;
        rd   = 2;
        v_rd = 0;
        #10ns write = 0;
        v_rd = 0;
        #10ns rs1 = 0;
        rs2 = 31;
        #10ns rs1 = 2;
        rs2 = 1;
        #10ns rs1 = 1;
        rs2 = 2;
    end
endmodule
