use std::{collections::HashMap, sync::Arc, time::Instant};

use ruint::aliases::U256;
use ark_bn254::Fr;
use witness::BlackBoxFunction;

const BYTES: &[u8] = include_bytes!("../graph.bin");

fn main() {
    let data = r#"
    {
        "a": ["10"]
    }"#;


    let inputs: HashMap<String, Vec<U256>> = serde_json::from_str(data).unwrap();

    let graph = witness::init_graph(BYTES).unwrap();

    let mut bbfs: HashMap<String, BlackBoxFunction> = HashMap::new();
    bbfs.insert("inv".to_string(), Arc::new(move |args: &[Fr]| -> Fr {
        if args[0] == Fr::from(0) {
            Fr::from(0)
        } else {
            Fr::from(1) / args[0]
        }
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
