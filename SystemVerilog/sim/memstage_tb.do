add wave -label clk sim:/memstage_tb/memstage/clk
add wave -label reset_n sim:/memstage_tb/memstage/reset_n
add wave -label enable sim:/memstage_tb/memstage/enable
add wave -group in -label instruction_address -radix dec sim:/memstage_tb/memstage/in/instruction_address
add wave -group in -label rd -radix uns sim:/memstage_tb/memstage/in/rd
add wave -group in -label imm -radix dec sim:/memstage_tb/memstage/in/imm
add wave -group in -label write sim:/memstage_tb/memstage/in/write
add wave -group in -label memop -radix uns sim:/memstage_tb/memstage/in/memop
add wave -group in -label load sim:/memstage_tb/memstage/in/load
add wave -group in -label store sim:/memstage_tb/memstage/in/store
add wave -group in -label branch sim:/memstage_tb/memstage/in/branch
add wave -group in -label jal sim:/memstage_tb/memstage/in/jal
add wave -group in -label jalr sim:/memstage_tb/memstage/in/jalr
add wave -group in -label rs2_read -radix dec sim:/memstage_tb/memstage/in/rs2_read
add wave -group in -label alu_out -radix dec sim:/memstage_tb/memstage/in/alu_out
add wave -group out -label instruction_address -radix dec sim:/memstage_tb/memstage/out/instruction_address
add wave -group out -label rd -radix uns sim:/memstage_tb/memstage/out/rd
add wave -group out -label imm -radix dec sim:/memstage_tb/memstage/out/imm
add wave -group out -label write sim:/memstage_tb/memstage/out/write
add wave -group out -label load sim:/memstage_tb/memstage/out/load
add wave -group out -label branch sim:/memstage_tb/memstage/out/branch
add wave -group out -label jal sim:/memstage_tb/memstage/out/jal
add wave -group out -label jalr sim:/memstage_tb/memstage/out/jalr
add wave -group out -label alu_out -radix dec sim:/memstage_tb/memstage/out/alu_out
add wave -group out -label data_read -radix dec sim:/memstage_tb/memstage/out/data_read
add wave -group dmem -label address -radix dec sim:/memstage_tb/memstage/dmem/address
add wave -group dmem -label chip_select sim:/memstage_tb/memstage/dmem/chip_select
add wave -group dmem -label data_read -radix dec sim:/memstage_tb/memstage/dmem/data_read
add wave -group dmem -label read_data_valid sim:/memstage_tb/memstage/dmem/read_data_valid
add wave -group dmem -label data_write -radix dec sim:/memstage_tb/memstage/dmem/data_write
add wave -group dmem -label write_enable sim:/memstage_tb/memstage/dmem/write_enable
add wave -group dmem -label write_byte_enable -radix bin sim:/memstage_tb/memstage/dmem/write_byte_enable
add wave -r -group all -radix hex sim:/memstage_tb/memstage/*
