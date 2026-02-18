# s0 : GPIO addr
# s1 : seq addr
#	s1 : seq length
#	s1 + 4 : seq start
# s2 : rng
# s3 : led state
# s4 : 7-segment display table
# s5 : score in packed bcd
init:
	nop
	addi s0, zero, 1
	slli s0, s0, 16
	addi s4, zero, 1024
	addi t0, zero,  64 # 0
	sb t0, 0(s4)
	addi t0, zero, 121 # 1
	sb t0, 1(s4)
	addi t0, zero,  36 # 2
	sb t0, 2(s4)
	addi t0, zero,  48 # 3
	sb t0, 3(s4)
	addi t0, zero,  25 # 4
	sb t0, 4(s4)
	addi t0, zero,  18 # 5
	sb t0, 5(s4)
	addi t0, zero,   2 # 6
	sb t0, 6(s4)
	addi t0, zero, 120 # 7
	sb t0, 7(s4)
	addi t0, zero,   0 # 8
	sb t0, 8(s4)
	addi t0, zero,  16 # 9
	sb t0, 9(s4)
	# show message COUCOU
	addi t0, zero, 70 # C
	addi t1, zero, 64 # O
	addi t2, zero, 65 # U
	sb t0, 5(s0)
	sb t1, 4(s0)
	sb t2, 3(s0)
	sb t0, 2(s0)
	sb t1, 1(s0)
	sb t2, 0(s0)
start_screen: 
	# reset variables
	addi sp, s0, -4
	addi s1, zero, 0
	sw zero, 0(s1)
	addi s5, zero, 0
	# init leds
	addi s3, zero, 31
	sh s3, 6(s0)
	# reset rng
	addi s2, zero, 0
	# wait for key[3] press
	addi t0, zero, 8
0:	addi s2, s2, 1
	slli t1, s2, 15
	bne t1, zero, 1f
	# update leds
	addi t2, zero, 1
	and t2, t2, s3
	slli t2, t2, 10
	add s3, s3, t2
	srli s3, s3, 1
	sh s3, 6(s0)
1:	lh t3, 10(s0)
	and t0, t0, t3
	bne zero, t0, 0b
	# show message ------
	addi t0, zero, 63 # -
	sb t0, 0(s0)
	sb t0, 1(s0)
	sb t0, 2(s0)
	sb t0, 3(s0)
	sb t0, 4(s0)
	sb t0, 5(s0)
	# clear leds
	addi s3, zero, 0
	sh s3, 6(s0)
	# wait for key[3] release
	addi t0, zero, 8
0:	addi s2, s2, 1
	lh t3, 10(s0)
	xori t3, t3, -1
	and t0, t0, t3
	bne zero, t0, 0b
	# init score display
	xori t0, zero, -1
	sw t0, 0(s0)
	sh t0, 4(s0)
game_loop:
	jal ra, inc_seq
_gl:	addi s2, s2, 1
	# jal ra, skip_cheat
	jal ra, wait_rst
	jal ra, show_seq
	jal ra, listen_seq
	jal zero, game_loop
inc_seq:
	lw t0, 0(s1)
	andi t1, s2, 7
	addi t2, zero, 1
	sll t2, t2, t1
	add t3, s1, t0
	sb t2, 4(t3)
	addi t0, t0, 1
	sw t0, 0(s1)
	# update score
	addi t0, zero, 15
	addi t1, zero, 10
	addi t3, zero, 0
	addi t2, s0, 0
	addi t6, s0, 6
0:	and t4, s5, t0
	srl t4, t4, t3
	addi t4, t4, 1
	xori t5, t0, -1
	and s5, s5, t5
	blt t4, t1, 1f
	lb t5, 0(s4)     
	sb t5, 0(t2)
	addi t2, t2, 1
	addi t3, t3, 4
	slli t0, t0, 4
	blt t2, t6, 0b
1:	add t5, s4, t4
	sll t4, t4, t3
	add s5, s5, t4
	lb t5, 0(t5)
	sb t5, 0(t2)
	jalr zero, ra
skip_cheat:
	# if key[1] pressed
	addi t0, zero, 2
	lh t1, 10(s0)
	and t1, t1, t0
	bne t1, zero, 1f
	jal ra, sleep2
	jal zero, game_loop
1:	jalr zero, ra
wait_rst:
	lh t0, 8(s0)
	# andi t0, t0, 510
	bne t0, zero, 0f
	jalr zero, ra
0:	beq s3, zero, 1f
	addi s3, zero, 0
	jal zero, 2f
1:	addi s3, t0, 0
2:	sh s3, 6(s0)
	jal ra, sleep1
	jal zero, _gl
sleep0: # ~ 0.01s
	addi t6, zero, 1
	slli t6, t6, 16
0:	addi t6, t6, -1
	bge t6, zero, 0b
	jalr zero, ra
sleep1: # ~ 0.2s
	addi t6, zero, 1
	slli t6, t6, 20
0:	addi t6, t6, -1
	bge t6, zero, 0b
	jalr zero, ra
sleep2: # ~ 0.4s
	addi t6, zero, 1
	slli t6, t6, 21
0:	addi t6, t6, -1
	bge t6, zero, 0b
	jalr zero, ra
sleep4: # ~ 0.8s
	addi t6, zero, 1
	slli t6, t6, 22
0:	addi t6, t6, -1
	bge t6, zero, 0b
	jalr zero, ra
flash_leds:
	sw ra, 0(sp)
	addi sp, sp, -4
	jal ra, sleep2
	addi s3, zero, 0
	sh s3, 6(s0)
	jal ra, sleep2
	xori s3, s3, -1
	sh s3, 6(s0)
	jal ra, sleep1
	xori s3, s3, -1
	sh s3, 6(s0)
	jal ra, sleep0
	addi sp, sp, 4
	lw ra, 0(sp)
	jalr zero, ra
show_seq:
	sw ra, 0(sp)
	addi sp, sp, -4
	addi s3, zero, 0
	sh s3, 6(s0)
	addi t0, s1, 4
	lw t1, 0(s1)
	add t1, t1, t0
0:	jal ra, sleep4
	jal ra, sleep4
	lbu t2, 0(t0)
	xor s3, s3, t2
	sh s3, 6(s0)
	addi t0, t0, 1
	blt t0, t1, 0b
	jal ra, flash_leds
	addi sp, sp, 4
	lw ra, 0(sp)
	jalr zero, ra
listen_seq:
	sw ra, 0(sp)
	addi sp, sp, -4
	addi t0, s1, 4
	lw t1, 0(s1)
	add t1, t1, t0
	addi t2, zero, 255
0:	jal ra, listen_one
	addi t0, t0, 1
	blt t0, t1, 0b
	jal ra, flash_leds
	addi sp, sp, 4
	lw ra, 0(sp)
	jalr zero, ra
listen_one:
	sw ra, 0(sp)
	addi sp, sp, -4
	lbu t3, 0(t0)
	lh t4, 8(s0)
0:	lh t5, 8(s0)
	addi s2, s2, 1
	jal ra, sleep0
	beq t4, t5, 0b
	xor t4, t4, t5
	xor s3, s3, t3
	sh s3, 6(s0)
	bne t4, t3, 1f
	addi sp, sp, 4
	lw ra, 0(sp)
	jalr zero, ra
1:	jal ra, sleep1
	xor s3, s3, t3
	sh s3, 6(s0)
	jal ra, sleep1
	xor s3, s3, t3
	sh s3, 6(s0)
	jal ra, sleep1
	xor s3, s3, t3
	sh s3, 6(s0)
	jal ra, sleep2
	xor s3, s3, t3
	sh s3, 6(s0)
	jal ra, sleep2
	xor s3, s3, t3
	sh s3, 6(s0)
	jal ra, sleep4
	jal zero, start_screen
