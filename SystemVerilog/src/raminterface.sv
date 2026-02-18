module raminterface (
    input  logic                 clk,
    input  logic                 chip_select,
    input  logic          [31:0] d_address,
    input  logic          [ 3:0] memop,
    output logic          [31:0] d_data_read,
    input  logic                 d_write_enable,
    input  logic          [31:0] d_data_write,
           memory_if.DEST        dmem
);
    logic [3:0] read_memop;
    logic [31:0] read_address;
    logic [4:0] offset;

    always_ff @(posedge clk) begin
        read_address <= d_address;
        read_memop <= memop;
    end

    always_comb begin
        offset = d_address[1:0] << 3;
        dmem.chip_select = chip_select;
        dmem.data_write = d_data_write << offset;
        dmem.write_enable = d_write_enable;
        dmem.address = {{d_address[31:2]}, 2'b00};

        case (read_memop[3])
            0: begin
                case (read_memop)
                    // LB
                    4'b0000:
                    case (read_address[1:0])
                        2'b00:   d_data_read = $signed(dmem.data_read[7:0]);
                        2'b01:   d_data_read = $signed(dmem.data_read[15:8]);
                        2'b10:   d_data_read = $signed(dmem.data_read[23:16]);
                        2'b11:   d_data_read = $signed(dmem.data_read[31:24]);
                        default: d_data_read = 0;
                    endcase
                    // LH
                    4'b0001:
                    case (read_address[1:0])
                        2'b00:   d_data_read = $signed(dmem.data_read[15:0]);
                        2'b10:   d_data_read = $signed(dmem.data_read[31:16]);
                        default: d_data_read = 0;
                    endcase
                    // LW
                    4'b0010: d_data_read = dmem.data_read;
                    // LBU
                    4'b0100:
                    case (read_address[1:0])
                        2'b00:   d_data_read = dmem.data_read[7:0];
                        2'b01:   d_data_read = dmem.data_read[15:8];
                        2'b10:   d_data_read = dmem.data_read[23:16];
                        2'b11:   d_data_read = dmem.data_read[31:24];
                        default: d_data_read = 0;
                    endcase
                    // LHU
                    4'b0101:
                    case (read_address[1:0])
                        2'b00:   d_data_read = dmem.data_read[15:0];
                        2'b10:   d_data_read = dmem.data_read[31:16];
                        default: d_data_read = 0;
                    endcase
                    default: d_data_read = 0;
                endcase
            end
            default: begin
                d_data_read = 0;
            end
        endcase
        case (memop[3])
            1: begin
                case (memop)
                    // SB
                    4'b1000:
                    case (d_address[1:0])
                        2'b00:   dmem.write_byte_enable = 4'b0001;
                        2'b01:   dmem.write_byte_enable = 4'b0010;
                        2'b10:   dmem.write_byte_enable = 4'b0100;
                        2'b11:   dmem.write_byte_enable = 4'b1000;
                        default: dmem.write_byte_enable = 4'b0000;
                    endcase
                    // SH
                    4'b1001:
                    case (d_address[1:0])
                        2'b00:   dmem.write_byte_enable = 4'b0011;
                        2'b10:   dmem.write_byte_enable = 4'b1100;
                        default: dmem.write_byte_enable = 4'b0000;
                    endcase
                    // SW
                    4'b1010: dmem.write_byte_enable = 4'b1111;
                    default: dmem.write_byte_enable = 4'b0000;
                endcase
            end
            default: begin
                dmem.write_byte_enable = 0;
            end
        endcase
    end
endmodule
