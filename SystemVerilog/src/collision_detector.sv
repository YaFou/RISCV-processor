module collision_detector (
	input logic write_ins1,
	input logic write_ins2,
	input logic [4:0] rd_ins1,
	input logic [4:0] rd_ins2,
	input logic [4:0] rs1_ins2,
	input logic [4:0] rs2_ins2,
	input logic [4:0] rs1_ins3,
	input logic [4:0] rs2_ins3,
	output logic collision_ins2,
	output logic collision_ins3
);
	always_comb	begin
		if (!write_ins1) collision_ins2 = 0;
		else begin
			collision_ins2 = (rs1_ins2 != 0 && rd_ins1 == rs1_ins2)
				|| (rs2_ins2 != 0 && rd_ins1 == rs2_ins2);
			collision_ins3 = (rs1_ins3 != 0 && rd_ins1 == rs1_ins3)
				|| (rs2_ins3 != 0 && rd_ins1 == rs2_ins3);
		end

		if (!write_ins2) collision_ins3 = 0;
		else collision_ins3 = (rs1_ins3 != 0 && rd_ins2 == rs1_ins3)
			|| (rs2_ins3 != 0 && rd_ins2 == rs2_ins3);
	end
endmodule
