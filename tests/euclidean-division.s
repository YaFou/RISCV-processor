  addi x1, x0, 100
  sw x1, 128 # A
  addi x1, x0, 42
  sw x1, 132 # B
  addi x1, x0, 0
  sw x1, 136 # Q
  addi x1, x0, 0
  sw x1, 140 # R
  
main:
  addi x1, x0, 0
  lw x2, 128 # A
  lw x3, 132 # B
0:
  blt x2, x3, 16 # 1f
  sub x2, x2, x3
  addi x1, x1, 1
  jal x0, -12 # 0b

1:
  sw x1, 136 # Q
  sw x2, 140 # R

  jal x0, 0
