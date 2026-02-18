module idstage_tb ();
    logic clk;
    logic reset_n;
    logic enable;
    riscv_state_if in ();
    riscv_state_if out ();
    logic [ 4:0] rs1;
    logic [ 4:0] rs2;
    logic [31:0] rs1_read;
    logic [31:0] rs2_read;

    always_ff @(posedge clk) begin
        rs1_read <= rs1;
        rs2_read <= rs2;
    end

    idstage idstage (
        .clk(clk),
        .reset_n(reset_n),
        .enable(enable),
        .in(in.ID_IN),
        .out(out.ID_OUT),
        .rs1(rs1),
        .rs2(rs2),
        .rs1_read(rs1_read),
        .rs2_read(rs2_read)
    );

    always #10ns clk = ~clk;

    initial begin
        clk = 0;
        reset_n = 0;
        enable = 1;
        #50ns @(posedge clk) reset_n = 1;
        in.instruction_read = 32'h003100b3;  // add x1, x2, x3
        in.instruction_address = 0;
        @(posedge clk) in.instruction_read = 32'h07f280e7;  // jalr x1, 127(x5)
        in.instruction_address = 4;
        @(posedge clk) in.instruction_read = 32'h0000006f;  // jal x0, 0
        in.instruction_address = 100;
    end
endmodule
