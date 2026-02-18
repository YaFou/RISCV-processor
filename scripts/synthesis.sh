#!/usr/bin/bash
cd "$(dirname $0)/../SystemVerilog/syn"
if [ "$1" != "program" ]; then
	make $1
fi
make program
