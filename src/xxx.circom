pragma circom 2.1.6;

function inv(in) {
    return in!=0 ? 1/in : 0;
}

template IsZero() {
    signal input in;
    signal output out;

    signal i;

    i <-- inv(in);

    out <== -in*i+1;
    in*out === 0;
}

template Example () {
    signal input a;
    signal output c;
    
    c <== IsZero()(a);
}

component main { public [ a ] } = Example();
