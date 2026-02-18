#!/usr/bin/bash

function helpmsg {
    echo " -~=vV^Vv= SystemVerilog formatter tool =vV^Vv=~-"
    echo "Usage: $0 [PATH1 [PATH2 [...]]]"
    echo "If path is a *.sv file, it will be formated."
    echo "If path is a directory, every *.sv found inside will be formated."
}

if [[ "$1" = "help" ]]; then
    helpmsg
    exit 0
fi

if [ -e /comelec ]; then
    echo "Found COMELEC directory"
    export PATH=/comelec/softs/bin:$PATH
fi

function format {
    verible-verilog-format --inplace --port_declarations_alignment align --indentation_spaces 4 --expand_coverpoints --named_port_alignment flush-left --wrap_end_else_clauses $1 \
    && echo "$1 formated"
}

export -f format

find $@ | grep \.sv$ | xargs -I {} bash -c "format {}" || echo "Run '$0 help' to show help."
