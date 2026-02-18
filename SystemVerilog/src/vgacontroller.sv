module vgacontroller (
    input  logic       clock_50,
    input  logic       reset_n,
    output logic       VGA_CLK,
    output logic       VGA_HS,
    output logic       VGA_VS,
    output logic       VGA_BLANK,
    output logic [7:0] VGA_R,
    output logic [7:0] VGA_G,
    output logic [7:0] VGA_B,
    output logic       VGA_SYNC,
    memory_if.DEST framebuffer
);
    localparam int horizont_res = 800;
    localparam int horizont_FP = 56;
    localparam int horizont_SP = 120;
    localparam int horizont_BP = 64;
    localparam int vertical_res = 600;
    localparam int vertical_FP = 37;
    localparam int vertical_SP = 6;
    localparam int vertical_BP = 23;
    localparam int max_horizont = horizont_res + horizont_FP + horizont_SP + horizont_BP ;
    localparam int max_vertical = vertical_res + vertical_FP + vertical_SP + vertical_BP ;
    logic [$clog2(max_vertical)-1:0] j;
    logic [$clog2(max_horizont)-1:0] i;
    logic [7:0] x;
    logic [6:0] y;

    always_comb begin
        x = (i - horizont_BP + 1) / 5;
        y = (j - vertical_BP) / 5;
        framebuffer.chip_select = 1;
        framebuffer.address = {y, x, 2'b00};
    end

    always_comb begin
        VGA_CLK = clock_50;
        VGA_HS = !(((horizont_BP + horizont_res + horizont_FP) <= i) && (i < (horizont_BP + horizont_res + horizont_FP + horizont_SP)));
        VGA_VS = !(((vertical_BP + vertical_res + vertical_FP) <= j) && (j < (vertical_BP + vertical_res + vertical_FP + vertical_SP)));
        VGA_BLANK = (i >= horizont_BP) && (j >= vertical_BP) && (i < horizont_res + horizont_BP) && (j < vertical_res + vertical_BP);
        VGA_SYNC = 1'b1;

        if ((i >= horizont_BP) && (j >= vertical_BP) && (i < horizont_res + horizont_BP) && (j < vertical_res + vertical_BP)) begin
            VGA_B = framebuffer.data_read[7:0];
            VGA_G = framebuffer.data_read[15:8];
            VGA_R = framebuffer.data_read[23:16];
        end
        else begin
            VGA_R = 8'h00;
            VGA_G = 8'h00;
            VGA_B = 8'h00;
        end
    end

    always_ff @(posedge clock_50)
    if (!reset_n) begin
	i <= '0;
	j <= '0;
    end else begin
        i <= i + 1;
        if (i == horizont_res + horizont_FP + horizont_SP + horizont_BP -1) begin
            i <= 0;
            j <= j + 1;
	    if (j == vertical_res + vertical_FP + vertical_SP + vertical_BP) begin
		    j <= 0;
	    end
        end
    end
endmodule
