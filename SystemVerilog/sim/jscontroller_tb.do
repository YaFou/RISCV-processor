add wave -label clk sim:/jscontroller_tb/clk
add wave -label reset_n sim:/jscontroller_tb/reset_n

add wave -label pad_clock sim:/jscontroller_tb/pad_clock
add wave -label pad_latch sim:/jscontroller_tb/pad_latch
add wave -label pad_data sim:/jscontroller_tb/pad_clock
add wave -label pad_shift_reg -radix bin sim:/jscontroller_tb/jscontroller/pad_shift_reg
add wave -label js_buttons -radix bin sim:/jscontroller_tb/jscontroller/js_buttons
