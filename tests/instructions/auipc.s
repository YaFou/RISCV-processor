nop
main:
    auipc x16, 0        # x16 <- PC
    li x1, -39          # x1 <- 1111 1111 1111 1111 1111 1111 1101 1001

    auipc x17, 0        # x17 <- PC + 12
    lui x2, 13          # x2 <- 0000 0000 0000 0000 1101 0000 0000 0000

    auipc x18, 0        # x18 <- PC + 20
    sw x1, x2

    auipc x19, 0        # x19 <- PC + 29
    lw x3, x2 

