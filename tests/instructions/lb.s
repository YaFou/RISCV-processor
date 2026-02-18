nop
main:
	lui x1, 0
	addi x1, x1, 1024

	li x1, 1024

	li x2, 57
	sb x2, 32(x1) # ram[1024 + 32] <- 39
<<<<<<< HEAD
	lb x3, 32(x1) # x3 <- ram[1024 + 32]
=======
	lb x3, 32(x1) # x3 <- 39
>>>>>>> refs/remotes/origin/main

	li x2, -57
	sb x2, -32(x1) # ram[1024 - 32] <- c7
	lb x4, -32(x1) # x4 <- ffffffc7
