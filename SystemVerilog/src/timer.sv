`ifdef SIMULATION
    // `define CYCLE_PER_INC 5
    // `define INC 20
    `define CYCLE_PER_INC 500
    `define INC 1
`else
    `define CYCLE_PER_INC 500
    `define INC 1
`endif

module timer (
    input logic clk,
    output logic [31:0] uptime = 0
);
    logic [8:0] count = 0;

    always_ff @(posedge clk) begin
        if (count > `CYCLE_PER_INC - 1) begin
            count <= 1;
            uptime <= uptime + `INC;
        end
        else begin
            count <= count + 1;
        end
    end
endmodule
