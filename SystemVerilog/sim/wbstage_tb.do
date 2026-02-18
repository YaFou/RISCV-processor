add wave -label clk sim:/wbstage_tb/wbstage/clk
add wave -label reset_n sim:/wbstage_tb/wbstage/reset_n
add wave -label enable sim:/wbstage_tb/wbstage/enable
add wave -group in -label instruction_address -radix dec sim:/wbstage_tb/wbstage/in/instruction_address
add wave -group in -label rd -radix uns sim:/wbstage_tb/wbstage/in/rd
add wave -group in -label imm -radix dec sim:/wbstage_tb/wbstage/in/imm
add wave -group in -label write sim:/wbstage_tb/wbstage/in/write
add wave -group in -label load sim:/wbstage_tb/wbstage/in/load
add wave -group in -label branch sim:/wbstage_tb/wbstage/in/branch
add wave -group in -label jal sim:/wbstage_tb/wbstage/in/jal
add wave -group in -label jalr sim:/wbstage_tb/wbstage/in/jalr
add wave -group in -label alu_out -radix dec sim:/wbstage_tb/wbstage/in/alu_out
add wave -group in -label data_read -radix dec sim:/wbstage_tb/wbstage/in/data_read
add wave -group out -label instruction_address -radix dec sim:/wbstage_tb/wbstage/out/instruction_address
add wave -group out -label imm -radix dec sim:/wbstage_tb/wbstage/out/imm
add wave -group out -label branch sim:/wbstage_tb/wbstage/out/branch
add wave -group out -label jal sim:/wbstage_tb/wbstage/out/jal
add wave -group out -label jalr sim:/wbstage_tb/wbstage/out/jalr
add wave -group out -label alu_out -radix dec sim:/wbstage_tb/wbstage/out/alu_out
add wave -group registers -label rd -radix uns sim:/wbstage_tb/wbstage/rd
add wave -group registers -label write sim:/wbstage_tb/wbstage/write
add wave -group registers -label v_rd -radix dec sim:/wbstage_tb/wbstage/v_rd
add wave -r -group all -radix hex sim:/wbstage_tb/wbstage/*
