add wave -label clk sim:/ifstage_tb/ifstage/clk
add wave -label reset_n sim:/ifstage_tb/ifstage/reset_n
add wave -label enable sim:/ifstage_tb/ifstage/enable
add wave -group in -label instruction_address -radix dec sim:/ifstage_tb/ifstage/in/instruction_address
add wave -group in -label imm -radix dec sim:/ifstage_tb/ifstage/in/imm
add wave -group in -label branch sim:/ifstage_tb/ifstage/in/branch
add wave -group in -label jal sim:/ifstage_tb/ifstage/in/jal
add wave -group in -label jalr sim:/ifstage_tb/ifstage/in/jalr
add wave -group in -label alu_out -radix dec sim:/ifstage_tb/ifstage/in/alu_out
add wave -group out -label instruction_address -radix dec sim:/ifstage_tb/ifstage/out/instruction_address
add wave -group out -label instruction_read -radix dec sim:/ifstage_tb/ifstage/out/instruction_read
add wave -r -group all -radix hex sim:/ifstage_tb/ifstage/*
