module test_VGA (
    input int i,
    input int j,
    output logic [7:0] VGA_R,
    output logic [7:0] VGA_G,
    output logic [7:0] VGA_B
);
    always_comb begin
        if (i < 400 && j < 300) begin
            VGA_R = 8'h00;
            VGA_G = 8'hFF;
            VGA_B = 8'h00;
        end else if (i >= 400 && j < 300) begin
            VGA_R = 8'h00;
            VGA_G = 8'h00;
            VGA_B = 8'hFF;
        end else if (i >= 400 && j >= 300) begin
            VGA_R = 8'hFF;
            VGA_G = 8'h00;
            VGA_B = 8'hFF;
        end else begin
            VGA_R = 8'hFF;
            VGA_G = 8'hFF;
            VGA_B = 8'hFF;
        end
    end
endmodule