// success: cargo +nightly r -r --target wasm32-wasip1-threads
// failure: cargo r -r --target wasm32-wasip1-threads

// If you haven't wasmtime
// cargo binstall wasmtime-cli
fn main() {
    println!("Hello, world!");

    std::thread::spawn(|| {
        println!("Hello from a thread!");
    })
    .join()
    .unwrap();
}

// use cargo-msrv to run this code on different rust versions
// stable versions:
// 1.89.0 failed
// cargo-msrv find --target wasm32-wasip1-threads --linear --max 1.78.0 --min 1.75.0 -- cargo run --target wasm32-wasip1-threads
// 1.78.0 failed
// cargo-msrv find --target wasm32-wasi-preview1-threads --ignore-lockfile --linear --max 1.77.2 --min 1.75.0 -- cargo run --target wasm32-wasi-preview1-threads
// 1.77.2 failed
// 1.73 failed
// 1.72 none
// all failed!!
