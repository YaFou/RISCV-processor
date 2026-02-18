module decode_tb ();

    logic [31:0] Instr;
    logic jalr;  // set de PC
    logic jal;  // incrementation instruction
    logic branch;
    logic store;  // write in data mem
    logic [3:0] op;  //opération de l'ALU
    logic [4:0] rs1;  //registre 1
    logic [4:0] rs2;  //registre 2
    logic [4:0] rd;  //registre destination
    logic write;  // write in register file
    logic [31:0] imm;  // immediate value
    logic ALUsrc;  // source de l'ALU entre imm et rs2
    logic load;
    logic [2:0] memop;

    decode decode (
        .Instr(Instr),
        .jalr(jalr),
        .jal(jal),
        .branch(branch),
        .store(store),
        .op(op),
        .rs1(rs1),
        .rs2(rs2),
        .rd(rd),
        .write(write),
        .imm(imm),
        .ALUsrc(ALUsrc),
        .load(load),
        .memop(memop)
    );
    initial begin
        Instr = 32'b10010010101010010111001000110111;  //LUI rd4 -447849
        #10ns;
        Instr = 32'b10010010101010010000001001100111;  //JALR
        #10ns;
        Instr = 32'b10010010101010010111001001101111;  //JAL
        #10ns;
        Instr = 32'b10010010101010010101001001100011;  //BGE
        #10ns;
        Instr = 32'b10010010101010010010001000000011;  //LW
        #10ns;
        Instr = 32'b10010010101010010100001000010011;  //XORI
        #10ns;
        Instr = 32'b10010010101010010100001000110011;  //XOR
    end
endmodule
