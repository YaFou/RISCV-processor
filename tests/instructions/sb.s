nop
main:
	li x1, 11
	li x2, 27
	sb x2, 32(x1) # ram[11 + 32] <- 1b
