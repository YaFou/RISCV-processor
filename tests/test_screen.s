    nop
    li s0, 0x200000
    li s3, 0xffaa00
    li s1, 160
    li s2, 120
    li t1, 0
    li t2, 0
    nop

draw:
    slli t3, t2, 8
    add t3, t3, t1
    slli t3, t3, 2
    add t3, t3, s0
    sw s3, 0(t3)

    addi t1, t1, 1
    blt t1, s1, draw
    
    addi t2, t2, 1
    li t1, 0
    blt t2, s2, draw

loop:
    j loop

