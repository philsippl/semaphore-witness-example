pragma circom 2.1.6;

include "babyjubjub/babyjubjub.circom";

template BabyJubJubIsInFrTest() {
    signal input in;
    signal output out;

    BabyJubJubScalarField() result <== BabyJubJubIsInFr()(in);
    out <== result.f;
}

component main = BabyJubJubIsInFrTest();