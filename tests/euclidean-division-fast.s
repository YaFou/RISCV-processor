  nop
  addi x1, x0, 256
  sw x1, 128 # A
  addi x1, x0, 6
  sw x1, 132 # B
  addi x1, x0, 0
  sw x1, 136 # Q
  addi x1, x0, 0
  sw x1, 140 # R

main:
  addi x1, x0, 31  # i = 31
  addi x2, x0, 0   # Q = 0
  addi x3, x0, 0   # R = 0
  lw x4, 128       # A = ...
  lw x5, 132       # B = ...

loop:              # while i > 0
  slli x3, x3, 1   # R = R << 1
  srl x16, x4, x1
  andi x16, x16, 1 
  or x3, x3, x16   # R(0) = A[i]
  blt x3, x5, 20   # if R >= D
  sub x3, x3, x5   # R = R - D
  addi x17, x0, 1
  sll x17, x17, x1
  or x2, x2, x17   # Q(i) = 1
fi:                # endif
  addi x1, x1, -1
  bge x1, x0, -36  # endwhile
  sw x2, 136       # Q
  sw x3, 140       # R

  jal x0, 0
