# s1 = adresse mémoire des chiffres
# s2 = compteur display 1
# s3 = compteur display 2
# s4 = compteur display 3
# s5 = compteur display 4
# s6 = compteur display 5
# s7 = compteur display 6
# s8 = adresse mémoire 7-segments

# Initialisation des nombres pour les 7-segments
li s1, 1024
li s8, 0x100000
li s9, 10

li t0, 64 # 0
sb t0, 0(s1)

li t0, 121 # 1
sb t0, 1(s1)

li t0, 36 # 2
sb t0, 2(s1)

li t0, 48 # 3
sb t0, 3(s1)

li t0, 25 # 4
sb t0, 4(s1)

li t0, 18 # 5
sb t0, 5(s1)

li t0, 2 # 6
sb t0, 6(s1)

li t0, 120 # 7
sb t0, 7(s1)

li t0, 0 # 8
sb t0, 8(s1)

li t0, 16 # 9
sb t0, 9(s1)

# Initialisation des compteurs
li s2, 0
li s3, 0
li s4, 0
li s5, 0
li s6, 0
li s7, 0

# Mise à jour des 7 segments
add t0, s1, s2
lb t0, t0
sb t0, 0(s8)

add t0, s1, s3
lb t0, t0
sb t0, 1(s8)

add t0, s1, s4
lb t0, t0
sb t0, 2(s8)

add t0, s1, s5
lb t0, t0
sb t0, 3(s8)

add t0, s1, s6
lb t0, t0
sb t0, 4(s8)

add t0, s1, s7
lb t0, t0
sb t0, 5(s8)

# Attente
li t0, 1048576
beqz t0, 12
dec t0
j -8

# Incrémentation
inc s2
blt s2, s9, -92
li s2, 0

inc s3
blt s3, s9, -104
li s3, 0

inc s4
blt s4, s9, -116
li s4, 0

inc s5
blt s5, s9, -128
li s5, 0

inc s6
blt s6, s9, -140
li s6, 0

inc s7
blt s7, s9, -152
li s7, 0
