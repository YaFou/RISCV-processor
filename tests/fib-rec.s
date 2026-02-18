	li t2, 1
	li sp, 0
	li a0, 10 
	call fib
0:
	j 0b
fib:
	addi sp, sp, 8
	sw ra, -8(sp)
	ble a0, t2, 0f
	addi a0, a0, -1
	sw a0, -4(sp)
	addi a0, a0, -1
	call fib
	lw t0, -4(sp)
	sw a0, -4(sp)
	mv a0, t0
	call fib
	lw t0, -4(sp)
	add a0, a0, t0
0:
	lw ra, -8(sp)
	addi sp, sp, -8
	ret
