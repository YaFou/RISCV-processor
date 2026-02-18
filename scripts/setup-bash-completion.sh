#!/usr/bin/bash

export PATH="$(realpath $(dirname ${BASH_SOURCE[0]}))":$PATH

if [ `basename $0` != "bash" ]; then
    echo "Usage: source $0"
fi

export SV_DIR=$(realpath $(dirname ${BASH_SOURCE[0]})/../SystemVerilog)

_simulate-system-verilog()
{
    local words=$(ls -1 "$SV_DIR/test/" | grep _tb\.sv$ | xargs -I {} basename "{}" | cut -d . -f 1)
    local cur=${COMP_WORDS[COMP_CWORD]}
    COMPREPLY=( $(compgen -W "$words" -- $cur) )
}

complete -F _simulate-system-verilog simulate-system-verilog.sh
