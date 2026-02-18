module jscontroller_tb;
    logic clk = 0;
    logic reset_n = 0;

    logic pad_clock;
    logic pad_latch;
    logic pad_data ;

    jscontroller #(
        .CLOCK_RATIO(8)
    ) jscontroller (
        .clk(clk),
        .reset_n(reset_n),
        .pad_clock(pad_clock),
        .pad_latch(pad_latch),
        .pad_data(pad_data),
        .js_buttons()
    );

    always #10ns clk = ~clk;

    logic [15:0] pad_shif_reg;
    bit[15:0] pad_key_vals[10] = '{
        16'ha0cf,
        16'hb0cf,
        16'hc0cf,
        16'hd0cf,
        16'he0cf,
        16'h00cf,
        16'h10cf,
        16'h20cf,
        16'h30cf,
        16'h40cf
        };

        int i = 0;
    always@(negedge pad_clock or posedge pad_latch)
        if(pad_latch) begin
            pad_shif_reg <= pad_key_vals[i];
            i++;
        end
        else
            pad_shif_reg <= {pad_shif_reg[14:0], 1'b0};

    assign pad_data = pad_shif_reg[15];

    initial begin
        #100ns;
        reset_n = 1;

    end
endmodule
