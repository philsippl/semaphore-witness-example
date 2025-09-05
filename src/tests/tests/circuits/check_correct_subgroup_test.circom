pragma circom 2.1.6;

include "babyjubjub/correct_sub_group.circom";

template Tester() {
    signal input in[2];
    signal output out[2];

    BabyJubJubPoint() { twisted_edwards } p;
    p.x <== in[0];
    p.y <== in[1];

    BabyJubJubCheckInCorrectSubgroup()(p);
}

component main = Tester();