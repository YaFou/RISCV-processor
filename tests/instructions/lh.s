nop
main:
	li x1, 1024

	li x2, 20986
	sh x2, 32(x1) # ram[1024 + 32] <- 51fa
	lh x3, 32(x1) # x3 <- 51fa

	li x2, -20986
	sh x2, -32(x1) # ram[1024 - 32] <- ae06
	lh x4, -32(x1) # x4 <- ffffae06
