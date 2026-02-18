	li x1, 42
	sw x1, 0
	nop
	nop
	li x2, 10
	nop
	lw x3, 0
	blt x2, x3, 0f
	li x4, 0
	j 1f
0:
	li x4, 1
1:
	nop
