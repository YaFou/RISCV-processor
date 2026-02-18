add wave -label address -radix hex sim:/memorymapper_tb/dmem_if/address
add wave -label ram sim:/memorymapper_tb/ram_if/chip_select
add wave -label gpio sim:/memorymapper_tb/gpio_if/chip_select
add wave -label framebuffer sim:/memorymapper_tb/framebuffer_if/chip_select
add wave -r -group all -radix hex sim:/memstage_tb/memstage/*
