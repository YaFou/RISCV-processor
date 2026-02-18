module pc_tb;

    logic [31:0] a;
    logic b;
    logic c;
    logic d;
    logic [31:0] s;

    pc pc1 (
        .next(a),
        .set(b),
        .enable(c),
        .clk(d),
        .IAddr(s)
    );

    initial begin
        a = 00000000000000000000000000000001;
        b = 1;
        c = 1;
        d = 0;
        #10ns;
        d = 1;
        #10ns;
        d = 0;
        b = 0;
        #10ns;
        d = 1;
        #10ns;
        d = 0;
        #10ns;
        d = 1;
        #10ns;
        c = 0;
        b = 1;
        #10ns;
        d = 1;
        #10ns;
        d = 0;
        c = 1;
        b = 1;
        #10ns;
        d = 1;
    end
endmodule
