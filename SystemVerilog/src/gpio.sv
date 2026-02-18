module gpio (
    input logic         clk,
          memory_if.SRC mem,

    ///////// hex  /////////
    output logic [6:0] hex0,
    output logic [6:0] hex1,
    output logic [6:0] hex2,
    output logic [6:0] hex3,
    output logic [6:0] hex4,
    output logic [6:0] hex5,

    ///////// key /////////
    input logic [3:0] key,

    ///////// ledr /////////
    output logic [9:0] ledr,

    ///////// sw /////////
    input logic [9:0] sw,

    input logic [31:0] timer,

    input logic [11:0] js0,
    input logic [11:0] js1,

    input logic [127:0] keyboard
);
  assign mem.read_data_valid = 1;

  // Lecture synchrone
  always_ff @(posedge clk)
    case (mem.address[31:2])
      0: mem.data_read <= {1'b0, hex3, 1'b0, hex2, 1'b0, hex1, 1'b0, hex0};
      1: mem.data_read <= {6'b0, ledr, 1'b0, hex5, 1'b0, hex4};
      2: mem.data_read <= {12'b0, key, 6'b0, sw};
      3: mem.data_read <= timer;
      4: mem.data_read <= {4'b0, js1, 4'b0, js0};
      5: mem.data_read <= keyboard[31:0];
      6: mem.data_read <= keyboard[63:32];
      7: mem.data_read <= keyboard[95:64];
      8: mem.data_read <= keyboard[127:96];
      default: mem.data_read <= 0;
    endcase

  // Écriture synchrone
  always_ff @(posedge clk)
    if (mem.write_enable)
      case (mem.address[31:2])
        0: begin
          if (mem.write_byte_enable[0]) hex0 <= mem.data_write;
          if (mem.write_byte_enable[1]) hex1 <= mem.data_write >> 8;
          if (mem.write_byte_enable[2]) hex2 <= mem.data_write >> 16;
          if (mem.write_byte_enable[3]) hex3 <= mem.data_write >> 24;
        end
        1: begin
          if (mem.write_byte_enable[0]) hex4 <= mem.data_write;
          if (mem.write_byte_enable[1]) hex5 <= mem.data_write >> 8;
          if (mem.write_byte_enable[2]) ledr[7:0] <= mem.data_write >> 16;
          if (mem.write_byte_enable[3]) ledr[9:8] <= mem.data_write >> 24;
        end
        default;
      endcase
endmodule
