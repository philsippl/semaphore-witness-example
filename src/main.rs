use std::{collections::HashMap, sync::Arc, time::Instant};

use ruint::aliases::U256;
use ark_bn254::Fr;
use witness::BlackBoxFunction;
use ark_ff::{fields::Field, LegendreSymbol};
use ark_ff::PrimeField;
use std::ops::{Shl, Shr};

const BYTES: &[u8] = include_bytes!("../graph.bin");

fn main() {

    // pub pk: [[BaseField; 2]; MAX_PUBLIC_KEYS],
    // pub pk_index: BaseField, // 0..6
    // pub s: ScalarField,
    // pub r: [BaseField; 2],
    // // Merkle proof
    // pub merkle_root: BaseField,
    // pub mt_index: BaseField,
    // pub siblings: [BaseField; MAX_DEPTH],
    // // OPRF query
    // pub beta: ScalarField,
    // pub rp_id: BaseField,
    // pub action: BaseField,
    // // Outputs
    // pub q: [BaseField; 2],

    let data = r#"  
{
  "nonce": ["18871704932868136054793192224838481843477328152662874950971209340503970202849"],
    "pk": ["18583516951849911137589213560287888058904264954447406129266479391375859118187", "11275976660222343476638781203652591255100967707193496820837437013048598741240"],
    "s": ["844202213024551061974819699373799994721267546216648061212774584691768882914"],
    "r": ["18482969738044558719601870399371551871028331462143105156168403962888626002309", "11041362094118129535951752107055687983663495968693090556995817607447416589661"],
    "merkle_root": ["10616566177709204113441441413440430542834072917433331872784739364327836665322"],
    "index": ["653"],
    "siblings": [
      "2276692615654762296369062350791857143858540739447513461287617473804955103126",
      "13721691983499918028351090247414996537303665840643865831659579087433220869394",
      "10504527072856625374251918935304995810363256944839645422147112326469942932346",
      "9922136640310746679589505888952316195107449577468486901753282935448033947801",
      "7072354584330803739893341075959600662170009672799717087821974214692377537543",
      "17885221558895888060441738558710283599239203102366021944096727770820448633434",
      "4176855770021968762089114227379105743389356785527273444730337538746178730938",
      "16310982107959235351382361510657637894710848030823462990603022631860057699843",
      "3605361703005876910845017810180860777095882632272347991398864562553165819321",
      "19777773459105034061589927242511302473997443043058374558550458005274075309994"
    ],
    "beta": ["1229480072495577306800228020644366805423157777295430051907138677321452514450"]
    }"#;

    let mut inputs = HashMap::new();
    let input0: HashMap<String, Vec<String>> = serde_json::from_str(data).unwrap();
    for (key, value) in input0 {
        inputs.insert(key, value.iter().map(|s|  U256::from_str_radix(s, 10).unwrap()).collect());
    }

    

    // let inputs: HashMap<String, Vec<U256>> = serde_json::from_str(data).unwrap();

    let graph = witness::init_graph(BYTES).unwrap();

    let mut bbfs: HashMap<String, BlackBoxFunction> = HashMap::new();
    bbfs.insert("bbfinv".to_string(), Arc::new(move |args: &[Fr]| -> Fr {
        // function bbfinv(in) {
        //     return in!=0 ? 1/in : 0;
        // }
        args[0].inverse().unwrap_or(Fr::ZERO)
    }));
    bbfs.insert("bbflegendre".to_string(), Arc::new(move |args: &[Fr]| -> Fr {
        match args[0].legendre() {
            LegendreSymbol::Zero => Fr::from(0u64),
            LegendreSymbol::QuadraticResidue => Fr::from(1u64),
            LegendreSymbol::QuadraticNonResidue => -Fr::from(1u64),
        }
    }));
    bbfs.insert("bbfsqrt_unchecked".to_string(), Arc::new(move |args: &[Fr]| -> Fr {
        args[0].sqrt().unwrap_or(Fr::ZERO)
    }));
    bbfs.insert("bbfh3".to_string(), Arc::new(move |args: &[Fr]| -> Fr {
        // function bbfh3(in) {
        //     return in != 0 ? 1/in : 0;
        // }
        args[0].inverse().unwrap_or(Fr::ZERO)
    }));
    bbfs.insert("bbfh4".to_string(), Arc::new(move |args: &[Fr]| -> Fr {
        // function bbfh4(in, n) {
        //     return n == 0 ? 0 : 2**n - in;
        // }
        if (args[1] == Fr::ZERO) {
            Fr::ZERO
        } else {
            let a: U256= args[1].into();
            let ls_limb = a.as_limbs()[0];
            let tmp: Fr = (U256::from(1).shl(ls_limb as usize)).try_into().unwrap();
            tmp - args[0]
        }
    }));
    bbfs.insert("bbfh5".to_string(), Arc::new(move |args: &[Fr]| -> Fr {
        // function bbfh5(neg, i) {
        //     return (neg >> i) & 1;
        // }
        let a: U256= args[0].into();
        let b: U256 = args[1].into();
        let ls_limb = b.as_limbs()[0];
        (a.shr(ls_limb as usize) & U256::from(1)).try_into().unwrap()
    }));
    bbfs.insert("bbfh6".to_string(), Arc::new(move |args: &[Fr]| -> Fr {
        // function bbfh6(l, a, na) {
        //     if (l != -1) {
        //         return a;
        //     } else {
        //         return na;
        //     }
        // }
        if args[0] != -Fr::ONE {
            args[1]
        } else {
            args[2]
        }
    }));
    bbfs.insert("bbfh7".to_string(), Arc::new(move |args: &[Fr]| -> Fr {
        // function bbfh7(in, i) {
        //     return (in >> i) & 1;
        // }
        let a: U256= args[0].into();
        let b: U256 = args[1].into();
        let ls_limb = b.as_limbs()[0];
        (a.shr(ls_limb as usize) & U256::from(1)).try_into().unwrap()
    }));
    

    let now = Instant::now();
    for _ in 0..10 {
        let _ = witness::calculate_witness(inputs.clone(), &graph, Some(&bbfs)).unwrap();
    }
    eprintln!("Calculation took: {:?}", now.elapsed() / 10);

    let witness = witness::calculate_witness(inputs, &graph, Some(&bbfs)).unwrap();
    for i in 0..witness.len() {
        println!("{:?}", witness[i]);
    }
}
