  addi t0, zero, 10
  sw t0, 128(zero)
  addi t0, zero, 5
  sb t0, 132(zero)
  addi t0, zero, 9
  sb t0, 133(zero)
  addi t0, zero, 1
  sb t0, 134(zero)
  addi t0, zero, 0
  sb t0, 135(zero)
  addi t0, zero, 7
  sb t0, 136(zero)
  addi t0, zero, 4
  sb t0, 137(zero)
  addi t0, zero, 6
  sb t0, 138(zero)
  addi t0, zero, 2
  sb t0, 139(zero)
  addi t0, zero, 8
  sb t0, 140(zero)
  addi t0, zero, 3
  sb t0, 141(zero)

main:
  addi sp, zero, 1020
  addi a1, zero, 132
  lw a2, 128
  add a2, a2, a1
  addi a2, a2, -1
  jal ra, quicksort # quicksort

end:
  jal zero, end # end

swap: # a3: j, a0: i
  lb t0, 0(a3)
  lb t1, 0(a0)
  sb t1, 0(a3)
  sb t0, 0(a0)
  jalr zero, ra

partition: # a1: lo, a2: hi
  sw ra, 0(sp)
  addi sp, sp, -4
  lb s0, 0(a2)          # pivot = A[hi]
  add a0, a1, zero      # i = lo
  add a3, a1, zero      # j = lo

loop:
  bge a3, a2, endwhile        # while j < hi
  lb t0, 0(a3)
  blt s0, t0, endif        # if A[j] <= pivot
  jal ra, swap           # swap A[i] with A[j]
  addi a0, a0, 1        # i = i + 1
endif:
  addi a3, a3, 1        # j = j + 1
  jal zero, loop
endwhile:
  jal ra, swap           # swap A[i] with A[hi]
  addi sp, sp, 4
  lw ra, 0(sp)
  jalr zero, ra

quicksort: # a1: lo, a2: hi
  bge a1, a2, return        # if lo >= hi return
  addi t0, zero, 132
  blt a1, t0, return        # if lo < list return
  sw ra, 0(sp)
  addi sp, sp, -4
  jal ra, partition           # i = partition(lo, hi)
  sw a0, 0(sp)
  sw a2, -4(sp)
  addi sp, sp, -8
  addi a2, a0, -1
  jal ra, quicksort           # quicksort(lo, p - 1)
  addi sp, sp, 8
  lw a0, 0(sp)
  lw a2, -4(sp)
  addi a1, a0, 1
  jal ra, quicksort           # quicksort(p + 1, hi)
  addi sp, sp, 4
  lw ra, 0(sp)
return:
  jalr zero, ra
