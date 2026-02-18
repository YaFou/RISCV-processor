`include "../src/_operations.sv"

module alu_tb ();
    logic [31:0] left, right, res;
    logic [3:0] op;

    alu alu (
        .left(left),
        .right(right),
        .res(res),
        .op(op)
    );

    initial begin
        left = 0;
        right = 0;

        // Opérations arithmétiques

        // ADD
        op = `OP_ALU_ADD;  // 0 0
        #10ns left = 1;  // > 0
        #10ns right = 2;  // > >
        #10ns left = -1;  // < >
        #10ns right = -2;  // < <
        #10ns left = 1;  // > <
        #10ns left = 0;  // 0 <
        #10ns

        // SUB
        op = `OP_ALU_SUB;  // 0 <
        #10ns left = -1;  // < <
        #10ns right = 2;  // < >
        #10ns left = 1;  // > >
        #10ns right = -2;  // > <
        #10ns left = 0;
        right = 2;  // 0 >
        #10ns

        // Opérations de comparaison

        // LE
        op = `OP_ALU_LT;
        left  = 1;
        right = 1;
        #10ns left = 2;
        #10ns right = 3;
        #10ns left = -1;
        #10ns right = -2;
        #10ns left = -3;
        #10ns left = 1;
        #10ns


        // LEU
        op = `OP_ALU_LTU;
        left  = 1;
        right = 1;
        #10ns left = 2;
        #10ns right = 3;
        #10ns left = -1;
        #10ns right = -2;
        #10ns left = -3;
        #10ns left = 1;
        #10ns


        // GEQ
        op = `OP_ALU_GE;
        left  = 1;
        right = 1;
        #10ns left = 2;
        #10ns right = 3;
        #10ns left = -1;
        #10ns right = -2;
        #10ns left = -3;
        #10ns left = 1;
        #10ns


        // GEQU
        op = `OP_ALU_GEU;
        left  = 1;
        right = 1;
        #10ns left = 2;
        #10ns right = 3;
        #10ns left = -1;
        #10ns right = -2;
        #10ns left = -3;
        #10ns left = 1;
        #10ns


        // EQ
        op = `OP_ALU_EQ;
        left  = 1;
        right = 1;
        #10ns left = 2;
        #10ns right = 3;
        #10ns left = -1;
        #10ns right = -2;
        #10ns left = -3;
        #10ns left = 1;
        #10ns

        // NEQ
        op = `OP_ALU_NE;
        left  = 1;
        right = 1;
        #10ns left = 2;
        #10ns right = 3;
        #10ns left = -1;
        #10ns right = -2;
        #10ns left = -3;
        #10ns left = 1;
        #10ns


        // Opérations sur les bits
        left = 'b10101001;
        right = 'b00100101;

        // XOR
        op = `OP_ALU_XOR;

        // OR
        #10ns op = `OP_ALU_OR;

        // AND
        #10ns op = `OP_ALU_AND;

        // SLL
        #10ns op = `OP_ALU_SLL;
        left  = 42;
        right = 2;
        // Attendu = 148
        #10ns left = -42;
        // Attendu = -148

        // SRL
        #10ns op = `OP_ALU_SRL;
        // Attendu = 1073741813
        #10ns left = 42;
        // Attendu = 10

        // SRA
        #10ns op = `OP_ALU_SRA;
        // Attendu = 10
        #10ns left = -42;
        // Attendu = -11
    end
endmodule
