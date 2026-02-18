nop
main:
	li x1, 30
	li x2, 5806
    sh x2, 32(x1) # ram[64] = 16ae
