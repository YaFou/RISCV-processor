`include "_operations.sv"

module decode (
    input  logic [31:0] Instr,
    output logic [ 3:0] op,       //opération de l'ALU
    output logic [ 4:0] rs1,      //registre 1
    output logic [ 4:0] rs2,      //registre 2
    output logic [ 4:0] rd,       //registre destination
    output logic        write,    // write in register file
    output logic [31:0] imm,      // immediate value
    output logic        ALUsrc1,  // source de l'ALU entre IAddr et rs1
    output logic        ALUsrc2,  // source de l'ALU entre imm et rs2
    output logic        store,
    output logic        load,
    output logic [ 3:0] memop,
    output logic        jalr,     // set de PC
    output logic        jal,      // incrementation instruction
    output logic        branch
);

    always_comb begin
        // initialisation des sorties
        jalr = 0;
        jal = 0;
        branch = 0;
        store = 0;
        op = 0;
        rs1 = Instr[19:15];
        rs2 = Instr[24:20];
        rd = Instr[11:7];
        write = 0;
        imm = 0;
        ALUsrc1 = 1;
        ALUsrc2 = 0;
        load = 0;
        memop = 4'b0000;

        case (Instr[6:0])
            7'b0000000: begin
                jalr = 0;
                jal = 0;
                branch = 0;
                store = 0;
                op = 0;
                rs1 = 0;
                rs2 = 0;
                write = 0;
                imm = 0;
                ALUsrc2 = 0;
                load = 0;
                memop = 4'b0000;
            end

            // LUI
            7'b0110111: begin
                op = `OP_ALU_ADD;
                rs1 = 0;
                rs2 = 0;
                imm = {Instr[31:12], 12'b000000000000};
                write = 1;
            end

            // AUIPC
            7'b0010111: begin
                op = `OP_ALU_ADD;
                ALUsrc1 = 0;
                rs1 = 0;
                rs2 = 0;
                imm = {Instr[31:12], 12'b000000000000};
                write = 1;
            end

            // JAL
            7'b1101111: begin
                op = `OP_ALU_ADD;
                jal = 1;
                imm = {{11{Instr[31]}}, Instr[31], Instr[19:12], Instr[20], Instr[30:21], 1'b0};
                write = 1;
                ALUsrc2 = 0;
                rs1 = 0;
                rs2 = 0;
            end

            // JALR
            7'b1100111: begin
                op = `OP_ALU_ADD;
                jalr = 1;
                write = 1;
                imm = {{20{Instr[31]}}, Instr[31:20]};
                rs2 = 0;
            end

            // BEQ, BNE, BLT, BGE, BLTU, BGEU
            7'b1100011: begin
                branch = 1;
                imm = {{19{Instr[31]}}, Instr[31], Instr[7], Instr[30:25], Instr[11:8], 1'b0};
                ALUsrc2 = 1;
                rd = 0;
                case (Instr[14:12])
                    3'b000:  op = `OP_ALU_EQ;  // BEQ
                    3'b001:  op = `OP_ALU_NE;  // BNE
                    3'b100:  op = `OP_ALU_LT;  // BLT
                    3'b101:  op = `OP_ALU_GE;  // BGE
                    3'b110:  op = `OP_ALU_LTU;  // BLTU
                    3'b111:  op = `OP_ALU_GEU;  // BGEU
                    default: op = 0;
                endcase
            end

            // LB, LH, LW, LBU, LHU
            7'b0000011: begin
                op = `OP_ALU_ADD;
                imm = {{20{Instr[31]}}, Instr[31:20]};
                write = 1;
                load = 1;
                memop = {1'b0, {Instr[14:12]}};
            end

            // SW, SH, SB
            7'b0100011: begin
                op = `OP_ALU_ADD;
                store = 1;
                rd = 0;
                imm = {{20{Instr[31]}}, Instr[31:25], Instr[11:7]};
                memop = {1'b1, {Instr[14:12]}};
            end

            // ADDI, SLTI, SLTIU, XORI, ORI, ANDI, SLLI, SRLI, SRAI
            7'b0010011: begin
                case (Instr[14:12])
                    3'b000: begin
                        imm = {{20{Instr[31]}}, Instr[31:20]};
                        op  = `OP_ALU_ADD;  //ADDI
                    end
                    3'b001: begin
                        imm = {{27{Instr[31]}}, Instr[24:20]};
                        op  = `OP_ALU_SLL;  //SLLI
                    end
                    3'b010: begin
                        imm = {{20{Instr[31]}}, Instr[31:20]};
                        op  = `OP_ALU_LT;  //SLTI
                    end
                    3'b011: begin
                        imm = {{20{Instr[31]}}, Instr[31:20]};
                        op  = `OP_ALU_LTU;  //SLTIU
                    end
                    3'b100: begin
                        imm = {{20{Instr[31]}}, Instr[31:20]};
                        op  = `OP_ALU_XOR;  //XORI
                    end
                    3'b101: begin
                        imm = {{27{Instr[31]}}, Instr[24:20]};
                        if (Instr[30]) op = `OP_ALU_SRA;
                        else op = `OP_ALU_SRL;  // SRAI SRLI
                    end
                    3'b110: begin
                        imm = {{20{Instr[31]}}, Instr[31:20]};
                        op  = `OP_ALU_OR;  //ORI
                    end
                    3'b111: begin
                        imm = {{20{Instr[31]}}, Instr[31:20]};
                        op  = `OP_ALU_AND;  //ANDI
                    end
                    default: op = 0;
                endcase
                write = 1;
                rs2 = 0;
            end

            // ADD, SUB, SLL, SLT, SLTU, XOR, SRL, SRA, OR, AND
            7'b0110011: begin
                case (Instr[14:12])
                    3'b000: begin
                        if (Instr[30]) op = `OP_ALU_SUB;
                        else if (Instr[25]) op = `OP_ALU_MUL;
                        else op = `OP_ALU_ADD;  //ADD SUB
                    end
                    3'b001:  op = `OP_ALU_SLL;  //SLL
                    3'b010:  op = `OP_ALU_LT;  //SLT
                    3'b011:  op = `OP_ALU_LTU;  //SLTU
                    3'b100:  op = `OP_ALU_XOR;  //XOR
                    3'b101: begin
                        if (Instr[30]) op = `OP_ALU_SRA;
                        else op = `OP_ALU_SRL;  // SRA SRL
                    end
                    3'b110:  op = `OP_ALU_OR;  //OR
                    3'b111:  op = `OP_ALU_AND;  //AND
                    default: op = 0;
                endcase
                write   = 1;
                ALUsrc2 = 1;
            end
            default: imm = 0;
        endcase
    end
endmodule
