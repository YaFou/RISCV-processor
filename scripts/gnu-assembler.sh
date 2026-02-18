#!/usr/bin/bash
romdata="rom_data.mif"
romdatatxt="rom_data.txt"

riscv64-linux-gnu-as -march=rv32i "$1" -o "tmp.o"
riscv64-linux-gnu-objdump -d "tmp.o"
riscv64-linux-gnu-objdump -d "tmp.o" | cut -f 2 | grep " $" | sed -e "s/ //g" > "$romdatatxt"
rm tmp.o

cat <<EOF > "$romdata"
WIDTH=32;
DEPTH=1024;
ADDRESS_RADIX=UNS;
DATA_RADIX=HEX;
CONTENT BEGIN
EOF
cat "$romdatatxt" | sed -e "s/^/:/" | sed -e "s/$/;/" | nl -v 0 >> "$romdata"
echo "END;" >> "$romdata"
