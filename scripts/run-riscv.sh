#!/usr/bin/bash

SCRIPT_DIR=$(dirname $0)
GIT_DIR=$SCRIPT_DIR/..

if [ "$1" != "" ]; then
    newromdata="$(realpath -m --relative-to="$GIT_DIR"  "$1")"
fi

cd "$GIT_DIR"

romdata="SystemVerilog/rom/rom_data.txt"

if [ -d "$newromdata" ]; then
    newromdata="$newromdata/rom_data.txt"
fi

echo "New ROM data: $newromdata"

restore ()
{
    if [ -f "$newromdata" ]; then
        echo "Restoring ROM data"
        if [ -f "$oldromdata" ]; then
            mv -f "$oldromdata" "$romdata"
        fi
    fi
}

assemble ()
{
    echo "Assembling $newromdata"
    cd assembler
    cargo run -q -- "../$newromdata" "../$romdata" > /dev/null
    if [ $? -ne 0 ]; then
        cd ..
        restore
        exit 1
    fi
    cd ..
}

move ()
{
    if [ -e "$romdata" ]; then
        oldromdata=$(mktemp -u -p "SystemVerilog/rom" "rom_data.txt.XXXX")
        echo "Moving existing ROM data to $(basename "$oldromdata")"
        mv "$romdata" "$oldromdata"
    fi
}

copy ()
{
    echo "Copying $newromdata"
    if [ "${newromdata: -4}" != ".txt" ]; then
        echo "WARNING: ROM data file should end in *.txt"
    fi
    cp "$newromdata" "$romdata"
}

if [ -f "$newromdata" ]; then
    if [ "$newromdata" != "$romdata" ]; then
        move
    fi
    if [ "${newromdata: -2}" = ".s" ]; then
        assemble
    else
        if [ "$newromdata" != "$romdata" ]; then
            copy
        fi
    fi
else
    echo "Unable to find ROM data"
fi

./scripts/simulate-system-verilog.sh DE1_SoC_tb

restore
