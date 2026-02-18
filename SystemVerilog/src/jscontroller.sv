module jscontroller #(
    parameter int CLOCK_RATIO = 512
) (
    input  logic clk,
    input  logic reset_n,
    output logic pad_clock,
    output logic pad_latch,
    input  logic pad_data,
    output logic [11:0] js_buttons
);
    localparam int CLOCK_RATIO_WIDTH = $clog2(CLOCK_RATIO);
    logic [CLOCK_RATIO_WIDTH - 1:0] div_counter;

    always_ff @(posedge clk)
        if (!reset_n)
            div_counter <= '1;
        else
            div_counter <= div_counter - 1;

    wire enable_st = (div_counter == 0);

    logic [5:0] state_counter;
    wire pad_clock_high = state_counter[0];

    always_ff @(posedge clk)
        if (!reset_n)
            state_counter <= 62;
        else if (enable_st)
            state_counter <= state_counter + 1;

    wire pad_shift = (state_counter < 32 && !pad_clock_high) && enable_st;
    wire pad_val = state_counter == 32  && enable_st;

    logic [15:0] pad_shift_reg;

    always_ff @(posedge clk)
        if (!reset_n) begin
            pad_shift_reg <= '1;
            js_buttons <= '1;
        end
        else begin
            if (pad_shift)
                pad_shift_reg <= {pad_data, pad_shift_reg[15:1]};
            if (pad_val)
                js_buttons <= pad_shift_reg;
        end

    assign pad_latch = (state_counter == 62);
    assign pad_clock = (state_counter < 32 && pad_clock_high);
endmodule
