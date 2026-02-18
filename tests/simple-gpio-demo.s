    nop
    li x1, 0x100000
    addi x2, x0, 1
    sb x2, 0(x1)
    slli x2, x2, 1
    sb x2, 1(x1)
    slli x2, x2, 1
    sb x2, 2(x1)
    slli x2, x2, 1
    sb x2, 3(x1)
    slli x2, x2, 1
    sb x2, 4(x1)
    slli x2, x2, 1
    sb x2, 5(x1)
    slli x2, x2, 1
    sh x2, 6(x1)
    slli x2, x2, 1
    sw x2, 8(x1)
    lw x2, 0(x1)
    sw x2, 0
    lw x3, 4(x1)
    sw x3, 4
    lw x4, 8(x1)
    sw x4, 8
    nop
    addi x6, x0, 1
    slli x6, x6, 12
    nop
    lh x5, 8(x1)
    andi x7, x5, x6
    blt x0, x7, 8
    sh x5, 6(x1)
    jal x0, -16
