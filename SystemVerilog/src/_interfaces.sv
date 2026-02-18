interface memory_if;
  logic [31:0] address;
  logic chip_select;

  logic [31:0] data_read;
  logic read_data_valid;

  logic [31:0] data_write;
  logic write_enable;
  logic [3:0] write_byte_enable;

  modport SRC(
      input address,
      input chip_select,

      output data_read,
      output read_data_valid,

      input data_write,
      input write_enable,
      input write_byte_enable
  );

  modport DEST(
      output address,
      output chip_select,

      input data_read,
      input read_data_valid,

      output data_write,
      output write_enable,
      output write_byte_enable
  );
endinterface

interface riscv_state_if;
  logic [31:0] instruction_address;
  logic [31:0] instruction_read;

  logic [4:0] rs1;
  logic [4:0] rs2;
  logic [4:0] rd;
  logic [31:0] imm;
  logic write;
  logic [3:0] alu_op;
  logic alu_src_left;
  logic alu_src_right;
  logic [3:0] memop;
  logic load;
  logic store;
  logic branch;
  logic jal;
  logic jalr;

  logic [31:0] v_rs1;
  logic [31:0] v_rs2;

  logic [31:0] alu_out;

  logic [31:0] data_read;

  modport IN(
      input instruction_address,
      input instruction_read,
      input rs1,
      input rs2,
      input rd,
      input imm,
      input write,
      input alu_op,
      input alu_src_left,
      input alu_src_right,
      input memop,
      input load,
      input store,
      input branch,
      input jal,
      input jalr,
      input v_rs1,
      input v_rs2,
      input alu_out,
      input data_read
  );

  modport OUT(
      output instruction_address,
      output instruction_read,
      output rs1,
      output rs2,
      output rd,
      output imm,
      output write,
      output alu_op,
      output alu_src_left,
      output alu_src_right,
      output memop,
      output load,
      output store,
      output branch,
      output jal,
      output jalr,
      output v_rs1,
      output v_rs2,
      output alu_out,
      output data_read
  );

  modport IF_OUT(output instruction_address, output instruction_read);

  modport ID_IN(
      input instruction_address,  // PASS THROUGH
      input instruction_read
  );

  modport ID_OUT(
      output instruction_address,  // PASS THROUGH
      output rs1,
      output rs2,
      output rd,
      output imm,
      output write,
      output alu_op,
      output alu_src_left,
      output alu_src_right,
      output memop,
      output load,
      output store,
      output branch,
      output jal,
      output jalr,

      output v_rs1,
      output v_rs2
  );

  modport EX_IN(
      input instruction_address,
      input rd,  // PASS THROUGH
      input imm,
      input write,  // PASS THROUGH
      input alu_op,
      input alu_src_left,
      input alu_src_right,
      input memop,  // PASS THROUGH
      input load,  // PASS THROUGH
      input store,  // PASS THROUGH
      input branch,  // PASS THROUGH
      input jal,  // PASS THROUGH
      input jalr,  // PASS THROUGH
      input v_rs1,
      input v_rs2
  );

  modport EX_OUT(
      output instruction_address,  // PASS THROUGH
      output rd,  // PASS THROUGH
      output write,  // PASS THROUGH
      output memop,  // PASS THROUGH
      output load,  // PASS THROUGH
      output store,  // PASS THROUGH
      output jal,  // PASS THROUGH
      output jalr,  // PASS THROUGH
      output v_rs2,  // PASS THROUGH
      output alu_out
  );

  modport MEM_IN(
      input instruction_address,  // PASS THROUGH
      input rd,  // PASS THROUGH
      input write,  // PASS THROUGH
      input memop,
      input load,
      input store,
      input jal,  // PASS THROUGH
      input jalr,  // PASS THROUGH
      input v_rs2,
      input alu_out
  );

  modport MEM_OUT(
      output instruction_address,  // PASS THROUGH
      output rd,  // PASS THROUGH
      output write,  // PASS THROUGH
      output load,  // PASS THROUGH
      output jal,  // PASS THROUGH
      output jalr,  // PASS THROUGH
      output alu_out,  // PASS THROUGH
      output data_read
  );

  modport WB_IN(
      input instruction_address,
      input rd,
      input write,
      input load,
      input jal,
      input jalr,
      input alu_out,
      input data_read
  );
endinterface
