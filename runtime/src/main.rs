use wasmtime::component::Val::U32;

fn convert_to_component(bytes: Vec<u8>) -> wasmtime::Result<Vec<u8>> {
    wit_component::ComponentEncoder::default()
        .module(&bytes)?
        .encode()
}

fn main() -> wasmtime::Result<()> {
    let component_path = std::env::var("COMPONENT_EXAMPLE_PATH").unwrap();
    println!("{}", component_path);
    // Instantiate the engine and store
    let engine = wasmtime::Engine::default();
    let mut store = wasmtime::Store::new(&engine, ());

    // Load the component from disk
    let bytes = std::fs::read(component_path)?;
    let component = wasmtime::component::Component::new(&engine, convert_to_component(bytes)?)?;
    let ty = component.component_type();

    for import in ty.exports(&engine) {
        println!("{:?}", import);
        match import.1 {
            wasmtime::component::types::ComponentItem::ComponentInstance(instance) => {
                for import in instance.exports(&engine) {
                    println!("{:?}", import);
                }
            }
            _ => {}
        }
    }

    // Configure the linker
    let mut linker = wasmtime::component::Linker::new(&engine);

    // The component expects one import `name` that
    // takes no params and returns a string
    // linker
    //     .root()
    //     .func_wrap("name", |_store, _params: ()| Ok((String::from("Alice"),)))?;

    // Instantiate the component
    let instance = linker.instantiate(&mut store, &component)?;

    let add_instance = instance
        .get_export_index(&mut store, None, "docs:adder/add")
        .expect("adder instance not found");
    let add_instance = instance
        .get_export_index(&mut store, Some(&add_instance), "add")
        .expect("add interface not found");
    let func = instance
        .get_func(&mut store, add_instance)
        .expect("add export not found");

    let mut result = [U32(0)];
    func.call(&mut store, &[U32(2), U32(2)], &mut result)?;

    println!("2 + 2 = {:?}", result);

    Ok(())
}
