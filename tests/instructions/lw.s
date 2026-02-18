nop
main:
	li x1, 1024

	li x2, 658507676
	sw x2, 32(x1) # ram[1024 + 32] <- 2740079c
	lw x3, 32(x1) # x3 <- 2740079c

	li x2, -658507676
	sw x2, -32(x1) # ram[1024 - 32] <- d8bff864
	lw x4, -32(x1) # x4 <- d8bff864
