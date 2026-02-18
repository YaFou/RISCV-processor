module framebuffer #(
    parameter int HORIZONTAL_WIDTH = 8,
    parameter int VERTICAL_WIDTH = 7
) (
    input logic         clk,
          memory_if.SRC readwrite,
          memory_if.SRC readonly
);
    localparam int SIZE = 1 << (HORIZONTAL_WIDTH + VERTICAL_WIDTH);
    localparam int  ADDR_WIDTH = $clog2(SIZE);

    (* ramstyle = "no_rw_check" *) logic [7:0] red[SIZE];
    (* ramstyle = "no_rw_check" *) logic [7:0] green[SIZE];
    (* ramstyle = "no_rw_check" *) logic [7:0] blue[SIZE];

    assign readwrite.read_data_valid = 1;
    assign readonly.read_data_valid = 1;

    // host read write
    wire [ADDR_WIDTH-1:0] hrw_addr = readwrite.address[ADDR_WIDTH+2-1:2];

    always_ff @(posedge clk) begin
        if (readwrite.write_enable && readwrite.chip_select) begin
            if (readwrite.write_byte_enable[0]) blue[hrw_addr] <= readwrite.data_write[7:0];
            if (readwrite.write_byte_enable[1]) green[hrw_addr] <= readwrite.data_write[15:8];
            if (readwrite.write_byte_enable[2]) red[hrw_addr] <= readwrite.data_write[23:16];
        end

        readwrite.data_read <= {
            8'h00,
            red[hrw_addr],
            green[hrw_addr],
            blue[hrw_addr]
        };
    end

    // display read
    wire [ADDR_WIDTH-1:0] dr_addr = readonly.address[ADDR_WIDTH+2-1:2];

    always_ff @(posedge clk)
        readonly.data_read <= {
            8'h00,
            red[dr_addr],
            green[dr_addr],
            blue[dr_addr]
        };
endmodule

