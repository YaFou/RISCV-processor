module ps2_controller (
    input logic clk,
    input logic reset_n,
    input logic ps2_clk,
    input logic ps2_data,
    output logic [7:0] keycode,
    output logic keycode_ready
);
  logic prev_frame_in_process;
  logic frame_in_process;
  logic [3:0] counter;

  always_ff @(posedge clk) begin
    prev_frame_in_process <= frame_in_process;
    if (prev_frame_in_process && !frame_in_process) keycode_ready <= 1;
    if (keycode_ready) keycode_ready <= 0;
  end

  always_ff @(posedge ps2_clk)
    if (!reset_n) begin
      frame_in_process <= 0;
      counter <= 0;
      keycode <= 0;
    end else if (!frame_in_process) begin
      frame_in_process <= 1;
      counter <= 0;
    end else if (counter == 9) frame_in_process <= 0;
    else begin
      counter <= counter + 1;
      if (counter >= 0 && counter <= 7) begin
        keycode[0] <= keycode[1];
        keycode[1] <= keycode[2];
        keycode[2] <= keycode[3];
        keycode[3] <= keycode[4];
        keycode[4] <= keycode[5];
        keycode[5] <= keycode[6];
        keycode[6] <= keycode[7];
        keycode[7] <= ps2_data;
      end
    end
endmodule
