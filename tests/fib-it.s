	li a0, 10
	li t0, 0
	beqz a0, end
	li t1, 1
loop:
	add t2, t0, t1
	mv t0, t1
	mv t1, t2
	dec a0
	bnez a0, loop
end:
	j end
