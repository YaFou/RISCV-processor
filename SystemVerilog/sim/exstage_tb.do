add wave -label clk sim:/exstage_tb/exstage/clk
add wave -label reset_n sim:/exstage_tb/exstage/reset_n
add wave -label enable sim:/exstage_tb/exstage/enable
add wave -group in -label instruction_address -radix dec sim:/exstage_tb/exstage/in/instruction_address
add wave -group in -label rd -radix uns sim:/exstage_tb/exstage/in/rd
add wave -group in -label imm -radix dec sim:/exstage_tb/exstage/in/imm
add wave -group in -label write sim:/exstage_tb/exstage/in/write
add wave -group in -label alu_op -radix uns sim:/exstage_tb/exstage/in/alu_op
add wave -group in -label alu_src_left sim:/exstage_tb/exstage/in/alu_src_left
add wave -group in -label alu_src_right sim:/exstage_tb/exstage/in/alu_src_right
add wave -group in -label memop -radix uns sim:/exstage_tb/exstage/in/memop
add wave -group in -label load sim:/exstage_tb/exstage/in/load
add wave -group in -label store sim:/exstage_tb/exstage/in/store
add wave -group in -label branch sim:/exstage_tb/exstage/in/branch
add wave -group in -label jal sim:/exstage_tb/exstage/in/jal
add wave -group in -label jalr sim:/exstage_tb/exstage/in/jalr
add wave -group in -label rs1_read -radix dec sim:/exstage_tb/exstage/in/rs1_read
add wave -group in -label rs2_read -radix dec sim:/exstage_tb/exstage/in/rs2_read
add wave -group out -label instruction_address -radix dec sim:/exstage_tb/exstage/out/instruction_address
add wave -group out -label rd -radix uns sim:/exstage_tb/exstage/out/rd
add wave -group out -label imm -radix dec sim:/exstage_tb/exstage/out/imm
add wave -group out -label write sim:/exstage_tb/exstage/out/write
add wave -group out -label memop -radix uns sim:/exstage_tb/exstage/out/memop
add wave -group out -label load sim:/exstage_tb/exstage/out/load
add wave -group out -label store sim:/exstage_tb/exstage/out/store
add wave -group out -label branch sim:/exstage_tb/exstage/out/branch
add wave -group out -label jal sim:/exstage_tb/exstage/out/jal
add wave -group out -label jalr sim:/exstage_tb/exstage/out/jalr
add wave -group out -label rs2_read -radix dec sim:/exstage_tb/exstage/out/rs2_read
add wave -group out -label alu_out -radix dec sim:/exstage_tb/exstage/out/alu_out
add wave -r -group all -radix hex sim:/exstage_tb/exstage/*
