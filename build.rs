use std::env;

fn main() {
    tonic_prost_build::compile_protos("proto/api.proto")
        .unwrap_or_else(|e| panic!("Failed to compile protos {:?}", e));

    let out_dir = env::var("OUT_DIR").unwrap();
    println!("{}", out_dir);
}
