fn main() {
    let string_data : Vec<String> = std::env::args().collect();
    println!("Command line String inputs: {:#?}", string_data);
    let num_data: Vec<f64> = string_data[1..].iter().map(|s| s.parse::<f64>().unwrap()).collect();
    println!("Parsed as f64 {:?}", num_data);
    let mut cluster_size_vec: Vec<i32> = num_data.iter().map(|_n| 0).collect();
    let mut cluster_mean_vec: Vec<f64> = num_data.iter().map(|_n| f64::INFINITY).collect();
    isoreg_dp::isoreg_dp(&num_data, &mut cluster_size_vec, &mut cluster_mean_vec);
    println!("Output means {:?}", cluster_mean_vec);
    println!("Output sizes {:?}", cluster_size_vec);
}
