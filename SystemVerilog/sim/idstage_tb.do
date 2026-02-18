add wave -label clk sim:/idstage_tb/idstage/clk
add wave -label reset_n sim:/idstage_tb/idstage/reset_n
add wave -label enable sim:/idstage_tb/idstage/enable
add wave -label rs1 -radix uns sim:/idstage_tb/idstage/rs1
add wave -label rs2 -radix uns sim:/idstage_tb/idstage/rs2
add wave -group in -label instruction_address -radix dec sim:/idstage_tb/idstage/in/instruction_address
add wave -group in -label instruction_read -radix hex sim:/idstage_tb/idstage/in/instruction_read
add wave -group out -label instruction_address -radix dec sim:/idstage_tb/idstage/out/instruction_address
add wave -group out -label rs1 -radix uns sim:/idstage_tb/idstage/out/rs1
add wave -group out -label rs2 -radix uns sim:/idstage_tb/idstage/out/rs2
add wave -group out -label rd -radix uns sim:/idstage_tb/idstage/out/rd
add wave -group out -label imm -radix dec sim:/idstage_tb/idstage/out/imm
add wave -group out -label write sim:/idstage_tb/idstage/out/write
add wave -group out -label alu_op -radix uns sim:/idstage_tb/idstage/out/alu_op
add wave -group out -label alu_src_left sim:/idstage_tb/idstage/out/alu_src_left
add wave -group out -label alu_src_right sim:/idstage_tb/idstage/out/alu_src_right
add wave -group out -label memop -radix uns sim:/idstage_tb/idstage/out/memop
add wave -group out -label load sim:/idstage_tb/idstage/out/load
add wave -group out -label store sim:/idstage_tb/idstage/out/store
add wave -group out -label branch sim:/idstage_tb/idstage/out/branch
add wave -group out -label jal sim:/idstage_tb/idstage/out/jal
add wave -group out -label jalr sim:/idstage_tb/idstage/out/jalr
add wave -group out -label rs1_read -radix dec sim:/idstage_tb/idstage/out/rs1_read
add wave -group out -label rs2_read -radix dec sim:/idstage_tb/idstage/out/rs2_read
add wave -r -group all -radix hex sim:/idstage_tb/idstage/*
