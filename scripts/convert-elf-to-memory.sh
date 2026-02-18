#!/usr/bin/bash

ROM_DIR="$(dirname "$0")/../SystemVerilog/rom"

ROM_SIZE_WORD=65536
RAM_SIZE_WORD=16383

ROM_SIZE=$((ROM_SIZE_WORD * 4))
RAM_SIZE=$((RAM_SIZE_WORD * 4))

if [ -z "$CARGO_TARGET_RISCV32I_UNKNOWN_NONE_ELF_OBJCOPY" ]; then
	CARGO_TARGET_RISCV32I_UNKNOWN_NONE_ELF_OBJCOPY="riscv64-unknown-elf-objcopy"
fi

# echo "Executable: $1"
$CARGO_TARGET_RISCV32I_UNKNOWN_NONE_ELF_OBJCOPY -O binary -j.text "$1" rom_data.bin
$CARGO_TARGET_RISCV32I_UNKNOWN_NONE_ELF_OBJCOPY -O binary -j.data "$1" ram_data.bin
# riscv64-unknown-elf-objdump -D "$1" | less

used_rom=$(wc -c rom_data.bin | cut -f 1 -d " ")
used_ram=$(wc -c ram_data.bin | cut -f 1 -d " ")

echo "ROM: $used_rom / $ROM_SIZE bytes ($(bc <<< "scale=1;100*$used_rom/$ROM_SIZE") %)"
echo "RAM: $used_ram / $RAM_SIZE bytes ($(bc <<< "scale=1;100*$used_ram/$RAM_SIZE") %)"

bin2txt () {
	od -A n -t x4 -w4 -v "$1" > "$2"
}

txt2mif () {
	echo "WIDTH=32;" > "$2"
	echo "DEPTH=$3;" >> "$2"
	echo "ADDRESS_RADIX=UNS;" >> "$2"
	echo "DATA_RADIX=HEX;" >> "$2"
	echo "CONTENT BEGIN" >> "$2"
	cat "$1" | sed -e "s/^/:/" | sed -e "s/$/;/" | nl -v 0 >> "$2"
	# leave the rest uninitialized
	echo "END;" >> "$2"
}

bin2txt rom_data.bin "$ROM_DIR/rom_data.txt"
bin2txt ram_data.bin "$ROM_DIR/ram_data.txt"
txt2mif "$ROM_DIR/rom_data.txt" "$ROM_DIR/rom_data.mif" $ROM_SIZE_WORD
txt2mif "$ROM_DIR/ram_data.txt" "$ROM_DIR/ram_data.mif" $RAM_SIZE_WORD
rm rom_data.bin
rm ram_data.bin
