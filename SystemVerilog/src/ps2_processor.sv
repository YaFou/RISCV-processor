module ps2_processor (
    input logic clk,
    input logic reset_n,
    input logic [7:0] keycode,
    input logic keycode_ready,
    output logic [127:0] keyboard
);
  logic pressed;
  logic shift;
  logic alt_gr;

  always_ff @(posedge clk)
    if (!reset_n) begin
      pressed <= 1;
      keyboard <= 0;
      shift <= 0;
      alt_gr <= 0;
    end else if (keycode_ready) begin
      case (keycode)
        8'h11: alt_gr <= pressed;
        8'h12: shift <= pressed;
        8'h59: shift <= pressed;
        8'h29: keyboard[8'h20] <= pressed;  // space
        8'h4a: keyboard[8'h21] <= pressed;  // !
        8'h26:
        if (alt_gr) keyboard[8'h23] <= pressed;  // #
        else if (shift) keyboard[8'h33] <= pressed;  // 3
        else keyboard[8'h22] <= pressed;  // "
        8'h5b: keyboard[8'h24] <= pressed;  // $
        8'h52: if (shift) keyboard[8'h25] <= pressed;  // %
        8'h16:
        if (shift) keyboard[8'h31] <= pressed;  // 1
        else keyboard[8'h26] <= pressed;  // &
        8'h25:
        if (alt_gr) keyboard[8'h7b] <= pressed;  // {
        else if (shift) keyboard[8'h34] <= pressed;  // 4
        else keyboard[8'h27] <= pressed;  // '
        8'h2e:
        if (alt_gr) keyboard[8'h5b] <= pressed;  // [
        else if (shift) keyboard[8'h35] <= pressed;  // 5
        else keyboard[8'h28] <= pressed;  // (
        8'h4e:
        if (alt_gr) keyboard[8'h5d] <= pressed;  // ]
        else keyboard[8'h29] <= pressed;  // )
        8'h5d: keyboard[8'h2a] <= pressed;  // *
        8'h55:
        if (alt_gr) keyboard[8'h7d] <= pressed;  // }
        else if (shift) keyboard[8'h2b] <= pressed;  // +
        else keyboard[8'h3d] <= pressed;  // =
        8'h3a:
        if (shift) keyboard[8'h3f] <= pressed;  // ?
        else keyboard[8'h2c] <= pressed;  // ,
        8'h36:
        if (alt_gr) keyboard[8'h7c] <= pressed;  // |
        else if (shift) keyboard[8'h36] <= pressed;  // 6
        else keyboard[8'h2d] <= pressed;  // -
        8'h41:
        if (shift) keyboard[8'h2e] <= pressed;  // .
        else keyboard[8'h3b] <= pressed;  // ;
        8'h49:
        if (shift) keyboard[8'h2f] <= pressed;  // /
        else keyboard[8'h3a] <= pressed;  // :
        8'h45:
        if (alt_gr) keyboard[8'h40] <= pressed;  // @
        else if (shift) keyboard[8'h30] <= pressed;  // 0
        8'h1e:
        if (alt_gr) keyboard[8'h7e] <= pressed;  // ~
        else if (shift) keyboard[8'h32] <= pressed;  // 2
        8'h3d:
        if (alt_gr) keyboard[8'h60] <= pressed;  // `
        else if (shift) keyboard[8'h37] <= pressed;  // 7
        8'h3e:
        if (alt_gr) keyboard[8'h5c] <= pressed;  // \
        else if (shift) keyboard[8'h38] <= pressed;  // 8
        else keyboard[8'h5f] <= pressed;  // _
        8'h46: if (shift) keyboard[8'h39] <= pressed;  // 9
        8'h61:
        if (shift) keyboard[8'h3e] <= pressed;  // >
        else keyboard[8'h3c] <= pressed;  // <
        8'h15:
        if (shift) keyboard[8'h41] <= pressed;  // A
        else keyboard[8'h61] <= pressed;  // a
        8'h32:
        if (shift) keyboard[8'h42] <= pressed;  // B
        else keyboard[8'h62] <= pressed;  // b
        8'h21:
        if (shift) keyboard[8'h43] <= pressed;  // C
        else keyboard[8'h63] <= pressed;  // c
        8'h23:
        if (shift) keyboard[8'h44] <= pressed;  // D
        else keyboard[8'h64] <= pressed;  // d
        8'h24:
        if (shift) keyboard[8'h45] <= pressed;  // E
        else keyboard[8'h65] <= pressed;  // e
        8'h2b:
        if (shift) keyboard[8'h46] <= pressed;  // F
        else keyboard[8'h66] <= pressed;  // f
        8'h34:
        if (shift) keyboard[8'h47] <= pressed;  // G
        else keyboard[8'h67] <= pressed;  // g
        8'h33:
        if (shift) keyboard[8'h48] <= pressed;  // H
        else keyboard[8'h68] <= pressed;  // h
        8'h43:
        if (shift) keyboard[8'h49] <= pressed;  // I
        else keyboard[8'h69] <= pressed;  // i
        8'h3b:
        if (shift) keyboard[8'h4a] <= pressed;  // J
        else keyboard[8'h6a] <= pressed;  // j
        8'h42:
        if (shift) keyboard[8'h4b] <= pressed;  // K
        else keyboard[8'h6b] <= pressed;  // k
        8'h4b:
        if (shift) keyboard[8'h4c] <= pressed;  // L
        else keyboard[8'h6c] <= pressed;  // l
        8'h4c:
        if (shift) keyboard[8'h4d] <= pressed;  // M
        else keyboard[8'h6d] <= pressed;  // m
        8'h31:
        if (shift) keyboard[8'h4e] <= pressed;  // N
        else keyboard[8'h6e] <= pressed;  // n
        8'h44:
        if (shift) keyboard[8'h4f] <= pressed;  // O
        else keyboard[8'h6f] <= pressed;  // o
        8'h4d:
        if (shift) keyboard[8'h50] <= pressed;  // P
        else keyboard[8'h70] <= pressed;  // p
        8'h1c:
        if (shift) keyboard[8'h51] <= pressed;  // Q
        else keyboard[8'h71] <= pressed;  // q
        8'h2d:
        if (shift) keyboard[8'h52] <= pressed;  // R
        else keyboard[8'h72] <= pressed;  // r
        8'h1b:
        if (shift) keyboard[8'h53] <= pressed;  // S
        else keyboard[8'h73] <= pressed;  // s
        8'h2c:
        if (shift) keyboard[8'h54] <= pressed;  // T
        else keyboard[8'h74] <= pressed;  // t
        8'h3c:
        if (shift) keyboard[8'h55] <= pressed;  // U
        else keyboard[8'h75] <= pressed;  // u
        8'h2a:
        if (shift) keyboard[8'h56] <= pressed;  // V
        else keyboard[8'h76] <= pressed;  // v
        8'h1a:
        if (shift) keyboard[8'h57] <= pressed;  // W
        else keyboard[8'h77] <= pressed;  // w
        8'h22:
        if (shift) keyboard[8'h58] <= pressed;  // X
        else keyboard[8'h78] <= pressed;  // x
        8'h35:
        if (shift) keyboard[8'h59] <= pressed;  // Y
        else keyboard[8'h79] <= pressed;  // y
        8'h1d:
        if (shift) keyboard[8'h5a] <= pressed;  // Z
        else keyboard[8'h7a] <= pressed;  // z
        8'h54: keyboard[8'h5e] <= pressed;  // ^
        8'h66: keyboard[8'h08] <= pressed;  // backspace
        8'h5a: keyboard[8'h0d] <= pressed;  // return
        8'h75: keyboard[8'h11] <= pressed;  // up
        8'h72: keyboard[8'h12] <= pressed;  // down
        8'h6b: keyboard[8'h13] <= pressed;  // left
        8'h74: keyboard[8'h14] <= pressed;  // right
        8'hf0: pressed <= 0;
        default: ;
      endcase
      if (!pressed) pressed <= 1;
    end
endmodule
