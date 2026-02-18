	nop
	li a0, 0x100000 // GPIO
loop:
	lhu t0, 16(a0)
	sh t0, 6(a0)
	j loop
