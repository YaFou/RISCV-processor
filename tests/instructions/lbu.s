nop
main:
	lui x1, 0
	addi x1, x1, 1024

	li x1, 1024

	li x2, 57
	sb x2, 32(x1) # ram[1024 + 32] <- 39
	lbu x3, 32(x1) # x3 <- 39

	li x2, -57
	sb x2, -32(x1) # ram[1024 - 32] <- c7
	lbu x4, -32(x1) # x4 <- c7
