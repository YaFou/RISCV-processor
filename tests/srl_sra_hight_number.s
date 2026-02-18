nop
main:
    li a0, 0 
    li a1, 0
    li a3, 256
    sb a0, 0(a0)
    addi a0, a0, 1
    addi a1, a1, 8
    bltu a0, a3, -12

    li a0, 0 
    li a3, 0xff
    li a5, 256
    li a4, 0x100000 # 0x100000 GPIO
    lb a1, 0(a0)
    bne a1,a0, 8
    li a3, 0
    addi a0, a0, 1
    addi a1, a1, 8
    bltu a0, a5, -20
    sb a3, 0(a4)

    





