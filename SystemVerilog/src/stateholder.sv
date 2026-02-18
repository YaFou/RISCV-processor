module stateholder (
    input logic              clk,
    input logic              reset_n,
    input logic              hold,
          riscv_state_if.IN  in,
          riscv_state_if.OUT out
);
    logic holding;
    riscv_state_if state ();

    always_ff @(posedge clk) begin
        holding <= hold;
        if (!holding) begin
            // state <= in;
            state.instruction_address <= in.instruction_address;
            state.instruction_read <= in.instruction_read;
            state.rd <= in.rd;
            state.imm <= in.imm;
            state.write <= in.write;
            state.alu_op <= in.alu_op;
            state.alu_src_left <= in.alu_src_left;
            state.alu_src_right <= in.alu_src_right;
            state.memop <= in.memop;
            state.load <= in.load;
            state.store <= in.store;
            state.branch <= in.branch;
            state.jal <= in.jal;
            state.jalr <= in.jalr;
            state.rs1_read <= in.rs1_read;
            state.rs2_read <= in.rs2_read;
            state.alu_out <= in.alu_out;
            state.data_read <= in.data_read;
        end
    end

    always_comb begin
        if (hold) begin
            // out = state;
            out.instruction_address = state.instruction_address;
            out.instruction_read = state.instruction_read;
            out.rd = state.rd;
            out.imm = state.imm;
            out.write = state.write;
            out.alu_op = state.alu_op;
            out.alu_src_left = state.alu_src_left;
            out.alu_src_right = state.alu_src_right;
            out.memop = state.memop;
            out.load = state.load;
            out.store = state.store;
            out.branch = state.branch;
            out.jal = state.jal;
            out.jalr = state.jalr;
            out.rs1_read = state.rs1_read;
            out.rs2_read = state.rs2_read;
            out.alu_out = state.alu_out;
            out.data_read = state.data_read;
        end
        else begin
            // out = in;
            out.instruction_address = in.instruction_address;
            out.instruction_read = in.instruction_read;
            out.rd = in.rd;
            out.imm = in.imm;
            out.write = in.write;
            out.alu_op = in.alu_op;
            out.alu_src_left = in.alu_src_left;
            out.alu_src_right = in.alu_src_right;
            out.memop = in.memop;
            out.load = in.load;
            out.store = in.store;
            out.branch = in.branch;
            out.jal = in.jal;
            out.jalr = in.jalr;
            out.rs1_read = in.rs1_read;
            out.rs2_read = in.rs2_read;
            out.alu_out = in.alu_out;
            out.data_read = in.data_read;
        end
    end
endmodule
