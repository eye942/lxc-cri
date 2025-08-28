use std::env;
use std::io::Write;
use std::path::PathBuf;

fn main() {
    tonic_prost_build::compile_protos("vendor/cri-api/pkg/apis/runtime/v1/api.proto")
        .expect("Protos should be to compilable");

    // Get the git tag of the cri-api submodule using the git2 crate
    let repo = git2::Repository::open_from_env().expect("Failed to open git repository");
    let submodules = repo.submodules().expect("Submodules should be available");
    let cri_api_submodule = submodules
        .iter()
        .find(|s| s.name() == Some("vendor/cri-api"))
        .expect("cri-api submodule should be available");
    let cri_api_version = cri_api_submodule
        .open()
        .expect("Failed to open cri-api submodule repository")
        .describe(git2::DescribeOptions::new().describe_tags())
        .expect("Tags should be available")
        .format(None)
        .expect("Failed to format tag");
    // let cri_api_version = cri_api_submodule
    //     .branch()
    //     .expect("Failed to get branch of cri-api submodule");
    println!("cargo:rustc-env=CRI_API_VERSION={}", cri_api_version);

    // let out_dir = env::var("OUT_DIR").unwrap();

    let lxc_root = env::current_dir()
        .expect("Current dir should be available.")
        .join("vendor/lxc");

    let header_path = lxc_root.join("src").canonicalize().unwrap();
    let build_path = lxc_root.join("build/src").canonicalize().unwrap();
    // Tell cargo to look for shared libraries in the specified directory
    println!("cargo:rustc-link-search={}", header_path.to_str().unwrap());

    // Tell cargo to tell rustc to link the system bzip2
    // shared library.
    // println!("cargo:rustc-link-lib=bz2");

    // The bindgen::Builder is the main entry point
    // to bindgen, and lets you build up options for
    // the resulting bindings.
    let bindings = bindgen::Builder::default()
        // The input header we would like to generate
        // bindings for.
        .header(header_path.join("lxc/lxccontainer.h").to_str().unwrap())
        // Tell bindgen to use the sysroot in wsl for system headers
        .clang_arg(format!("-I{}", build_path.to_str().unwrap()))
        // Tell cargo to invalidate the built crate whenever any of the
        // included header files changed.
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        // Finish the builder and generate the bindings.
        .generate()
        // Unwrap the Result and panic on failure.
        .expect("Unable to generate bindings");

    // Write the bindings to the $OUT_DIR/bindings.rs file.
    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    std::fs::File::create(out_path.join("CRI_API_VERSION"))
        .and_then(|mut f| f.write(cri_api_version.as_bytes()))
        .expect("Couldn't write cri-api version file!");

    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}
