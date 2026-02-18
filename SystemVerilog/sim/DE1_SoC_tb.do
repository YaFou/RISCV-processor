add wave -label clk sim:/DE1_SoC_tb/DE1_SoC/clock_50
add wave -label reset_n sim:/DE1_SoC_tb/DE1_SoC/reset_n

add wave -group controller -label if sim:/DE1_SoC_tb/DE1_SoC/riscv/controller/s0
add wave -group controller -label id sim:/DE1_SoC_tb/DE1_SoC/riscv/controller/s1
add wave -group controller -label ex sim:/DE1_SoC_tb/DE1_SoC/riscv/controller/s2
add wave -group controller -label mem sim:/DE1_SoC_tb/DE1_SoC/riscv/controller/s3
add wave -group controller -label wb sim:/DE1_SoC_tb/DE1_SoC/riscv/controller/s4

add wave -group pc -label instruction_address -radix uns sim:/DE1_SoC_tb/DE1_SoC/riscv/ifstage/imem/address
# add wave -group pc -label absolute_jump sim:/DE1_SoC_tb/DE1_SoC/riscv/ifstage/absolute_jump
# add wave -group pc -label relative_jump sim:/DE1_SoC_tb/DE1_SoC/riscv/ifstage/relative_jump
# add wave -group pc -label relative_to -radix uns sim:/DE1_SoC_tb/DE1_SoC/riscv/ifstage/relative_to
# add wave -group pc -label next -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/ifstage/next

add wave -group registers -label rs1 -radix uns sim:/DE1_SoC_tb/DE1_SoC/riscv/registerfile/rs1
add wave -group registers -label rs2 -radix uns sim:/DE1_SoC_tb/DE1_SoC/riscv/registerfile/rs2
add wave -group registers -label rd -radix uns sim:/DE1_SoC_tb/DE1_SoC/riscv/registerfile/rd
add wave -group registers -label Vrs1 -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/registerfile/v_rs1
add wave -group registers -label Vrs2 -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/registerfile/v_rs2
add wave -group registers -label Vrd -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/registerfile/v_rd

add wave -group dmem -label DAddr -radix hex sim:/DE1_SoC_tb/DE1_SoC/riscv/memstage/raminterface/d_address
add wave -group dmem -label memop -radix bin sim:/DE1_SoC_tb/DE1_SoC/riscv/memstage/raminterface/memop
add wave -group dmem -label load sim:/DE1_SoC_tb/DE1_SoC/riscv/memstage/in/load
add wave -group dmem -label store sim:/DE1_SoC_tb/DE1_SoC/riscv/memstage/in/store
add wave -group dmem -label RData -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/memstage/raminterface/d_data_read
add wave -group dmem -label WData -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/memstage/raminterface/d_data_write

add wave -group alu -label aluop -radix uns sim:/DE1_SoC_tb/DE1_SoC/riscv/exstage/in/alu_op
add wave -group alu -label src_left -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/exstage/in/alu_src_left
add wave -group alu -label src_right -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/exstage/in/alu_src_right
add wave -group alu -label left -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/exstage/alu_left
add wave -group alu -label right -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/exstage/alu_right
add wave -group alu -label res -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/exstage/alu_out

add wave -group gpio -label hex0 -radix hex sim:/DE1_SoC_tb/DE1_SoC/gpio/hex0
add wave -group gpio -label hex1 -radix hex sim:/DE1_SoC_tb/DE1_SoC/gpio/hex1
add wave -group gpio -label hex2 -radix hex sim:/DE1_SoC_tb/DE1_SoC/gpio/hex2
add wave -group gpio -label hex3 -radix hex sim:/DE1_SoC_tb/DE1_SoC/gpio/hex3
add wave -group gpio -label hex4 -radix hex sim:/DE1_SoC_tb/DE1_SoC/gpio/hex4
add wave -group gpio -label hex5 -radix hex sim:/DE1_SoC_tb/DE1_SoC/gpio/hex5
add wave -group gpio -label leds -radix bin sim:/DE1_SoC_tb/DE1_SoC/gpio/ledr
add wave -group gpio -label switches -radix bin sim:/DE1_SoC_tb/DE1_SoC/gpio/sw
add wave -group gpio -label keys -radix bin sim:/DE1_SoC_tb/DE1_SoC/gpio/key

add wave -group states -group fetched -label instruction_address -radix uns sim:/DE1_SoC_tb/DE1_SoC/riscv/fetched/instruction_address
add wave -group states -group fetched -label instruction_read -radix hex sim:/DE1_SoC_tb/DE1_SoC/riscv/fetched/instruction_read
add wave -group states -group decoded -label instruction_address -radix uns sim:/DE1_SoC_tb/DE1_SoC/riscv/decoded/instruction_address
add wave -group states -group decoded -label rs1 -radix uns sim:/DE1_SoC_tb/DE1_SoC/riscv/decoded/rs1
add wave -group states -group decoded -label rs2 -radix uns sim:/DE1_SoC_tb/DE1_SoC/riscv/decoded/rs2
add wave -group states -group decoded -label rd -radix uns sim:/DE1_SoC_tb/DE1_SoC/riscv/decoded/rd
add wave -group states -group decoded -label imm -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/decoded/imm
add wave -group states -group decoded -label write sim:/DE1_SoC_tb/DE1_SoC/riscv/decoded/write
add wave -group states -group decoded -label alu_op -radix uns sim:/DE1_SoC_tb/DE1_SoC/riscv/decoded/alu_op
add wave -group states -group decoded -label alu_src_left sim:/DE1_SoC_tb/DE1_SoC/riscv/decoded/alu_src_left
add wave -group states -group decoded -label alu_src_right sim:/DE1_SoC_tb/DE1_SoC/riscv/decoded/alu_src_right
add wave -group states -group decoded -label memop -radix bin sim:/DE1_SoC_tb/DE1_SoC/riscv/decoded/memop
add wave -group states -group decoded -label load sim:/DE1_SoC_tb/DE1_SoC/riscv/decoded/load
add wave -group states -group decoded -label store sim:/DE1_SoC_tb/DE1_SoC/riscv/decoded/store
add wave -group states -group decoded -label branch sim:/DE1_SoC_tb/DE1_SoC/riscv/decoded/branch
add wave -group states -group decoded -label jal sim:/DE1_SoC_tb/DE1_SoC/riscv/decoded/jal
add wave -group states -group decoded -label jalr sim:/DE1_SoC_tb/DE1_SoC/riscv/decoded/jalr
add wave -group states -group decoded -label rs1_read -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/decoded/rs1_read
add wave -group states -group decoded -label rs2_read -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/decoded/rs2_read
add wave -group states -group executed -label instruction_address -radix uns sim:/DE1_SoC_tb/DE1_SoC/riscv/executed/instruction_address
add wave -group states -group executed -label rd -radix uns sim:/DE1_SoC_tb/DE1_SoC/riscv/executed/rd
add wave -group states -group executed -label write sim:/DE1_SoC_tb/DE1_SoC/riscv/executed/write
add wave -group states -group executed -label memop -radix bin sim:/DE1_SoC_tb/DE1_SoC/riscv/executed/memop
add wave -group states -group executed -label load sim:/DE1_SoC_tb/DE1_SoC/riscv/executed/load
add wave -group states -group executed -label store sim:/DE1_SoC_tb/DE1_SoC/riscv/executed/store
add wave -group states -group executed -label jal sim:/DE1_SoC_tb/DE1_SoC/riscv/executed/jal
add wave -group states -group executed -label jalr sim:/DE1_SoC_tb/DE1_SoC/riscv/executed/jalr
add wave -group states -group executed -label rs2_read -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/executed/rs2_read
add wave -group states -group executed -label alu_out -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/executed/alu_out
add wave -group states -group mexecuted -label instruction_address -radix uns sim:/DE1_SoC_tb/DE1_SoC/riscv/mexecuted/instruction_address
add wave -group states -group mexecuted -label rd -radix uns sim:/DE1_SoC_tb/DE1_SoC/riscv/mexecuted/rd
add wave -group states -group mexecuted -label write sim:/DE1_SoC_tb/DE1_SoC/riscv/mexecuted/write
add wave -group states -group mexecuted -label load sim:/DE1_SoC_tb/DE1_SoC/riscv/mexecuted/load
add wave -group states -group mexecuted -label jal sim:/DE1_SoC_tb/DE1_SoC/riscv/mexecuted/jal
add wave -group states -group mexecuted -label jalr sim:/DE1_SoC_tb/DE1_SoC/riscv/mexecuted/jalr
add wave -group states -group mexecuted -label alu_out -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/mexecuted/alu_out
add wave -group states -group mexecuted -label data_read -radix dec sim:/DE1_SoC_tb/DE1_SoC/riscv/mexecuted/data_read

add wave -group all -r -radix hex sim:/DE1_SoC_tb/*
