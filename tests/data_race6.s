	li x1, 42
	li x2, 10
	sw x2, 0
	bnez x1, 0f
	nop
	nop
0:
	lw x2, 0
	mv x3, x2
	mv x4, x2
