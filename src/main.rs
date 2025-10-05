use tree_sitter::{Parser, WasmStore};

fn main() {
    {
        let engine = wasmtime::Engine::new(&wasmtime::Config::new())
            .expect("Failed to create Wasmtime engine");
        let mut parser = Parser::new();
        parser
            .set_wasm_store(WasmStore::new(&engine).unwrap())
            .unwrap();
        parser
    };
}
