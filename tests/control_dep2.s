	li x1, 42
	beqz x1, 0f
	addi x1, x1, 10
0:
	mv x2, x1
