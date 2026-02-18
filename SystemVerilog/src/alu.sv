`include "_operations.sv"

module alu (
    input  logic [31:0] left,
    input  logic [31:0] right,
    input  logic [ 3:0] op,
    output logic [31:0] res
);

    always_comb
        case (op)
            // Opérations arithmétiques
            `OP_ALU_ADD: res = left + right;
            `OP_ALU_SUB: res = left - right;

            // Opérations de comparaison
            `OP_ALU_LT:  res = $signed(left) < $signed(right);
            `OP_ALU_LTU: res = left < right;
            `OP_ALU_GE:  res = $signed(left) >= $signed(right);
            `OP_ALU_GEU: res = left >= right;
            `OP_ALU_EQ:  res = left == right;
            `OP_ALU_NE:  res = left != right;

            // Opérations sur les bits
            `OP_ALU_XOR: res = left ^ right;
            `OP_ALU_OR:  res = left | right;
            `OP_ALU_AND: res = left & right;
            `OP_ALU_SLL: res = left << right[4:0];
            `OP_ALU_SRL: res = left >> right[4:0];
            `OP_ALU_SRA: res = $signed(left) >>> right[4:0];
            default:     res = 0;
        endcase
endmodule
