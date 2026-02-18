#!/usr/bin/bash

if [ -e /comelec ]; then
    echo "Found COMELEC directory"
    export PATH=/comelec/softs/bin:$PATH
fi

SV_DIR=$(dirname $0)/../SystemVerilog
cd $SV_DIR

if [ "$1" = "--help" ]; then
    echo "Usage: $0 module_tb"
    echo "With \`module_tb\` the name of a testbench in SystemVerilog/test/"
    exit 0
fi

if [ -z "work" ]; then
    echo "Setting up ModelSim"
    vlib work
fi

vlog +acc "src/*.sv" "test/$1.sv" -define SIMULATION &&\
vsim $1 -t 10ns -do sim/$1.do
