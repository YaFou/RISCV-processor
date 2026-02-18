module graphic_interface (
    input  logic       clock_50,
    output logic       VGA_CLK,
    output logic       VGA_HS,
    output logic       VGA_VS,
    output logic       VGA_BLANK,
    output logic [7:0] VGA_R,
    output logic [7:0] VGA_G,
    output logic [7:0] VGA_B,
    output logic       VGA_SYNC
);
    localparam int horizont_res = 800;
    localparam int horizont_FP = 56;
    localparam int horizont_SP = 120;
    localparam int horizont_BP = 64;
    localparam int vertical_res = 600;
    localparam int vertical_FP = 37;
    localparam int vertical_SP = 6;
    localparam int vertical_BP = 23;
    int j = 0;
    int i = 0;
    logic [7:0] VGA_R_x;
    logic [7:0] VGA_G_x;
    logic [7:0] VGA_B_x;
    
    test_VGA test_VGA (
                    .i(i - horizont_BP),
                    .j(j - vertical_BP),
                    .VGA_R(VGA_R_x),
                    .VGA_G(VGA_G_x),
                    .VGA_B(VGA_B_x)
                );
    
    always_comb begin
        VGA_CLK = clock_50;
        VGA_HS = !(((horizont_BP + horizont_res + horizont_FP) <= i) && (i < (horizont_BP + horizont_res + horizont_FP + horizont_SP)));
        VGA_VS = !(((vertical_BP + vertical_res + vertical_FP) <= j) && (j < (vertical_BP + vertical_res + vertical_FP + vertical_SP)));
        VGA_BLANK = (i >= horizont_BP) && (j >= vertical_BP) && (i < horizont_res + horizont_BP) && (j < vertical_res + vertical_BP);
        VGA_SYNC = 1'b1;

        if ((i >= horizont_BP) && (j >= vertical_BP) && (i < horizont_res + horizont_BP) && (j < vertical_res + vertical_BP)) begin
            VGA_R = VGA_R_x;
            VGA_G = VGA_G_x;
            VGA_B = VGA_B_x;
        end
        else begin
            VGA_R = 8'hFF;
            VGA_G = 8'hFF;
            VGA_B = 8'hFF;
        end
    end

    always_ff @(posedge clock_50) begin
        i <= i + 1;
        if (i == horizont_res + horizont_FP + horizont_SP + horizont_BP) begin
            i <= 0;
            j <= j + 1;
        end
        if (j == vertical_res + vertical_FP + vertical_SP + vertical_BP) begin
            j <= 0;
        end
    end

endmodule