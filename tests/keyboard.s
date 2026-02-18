	li t0, 0x100000
loop:
	lb t1, 24(t0)
	sb t1, 6(t0)
	j loop
