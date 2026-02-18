ENTRY(_start)

MEMORY {
    ROM (rx) : ORIGIN = 0x00000000, LENGTH = 256K
    RAM (rw) : ORIGIN = 0x00000000, LENGTH = 64K
}

SECTIONS {
    .text : {
	*(.text._start)
        *(.text)
        *(.text*)
    } > ROM AT > ROM
    . = ALIGN(4);
    __text_end = .;
    .data : AT(__text_end) {
        *(.rodata*)
        *(.data)
        *(.bss)
    } > RAM
}
