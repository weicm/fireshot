fn main() {
    let runtime = fireshot::app::runtime::AppRuntime::new();
    println!(
        "Fireshot stage2 selection-annotation (contract={}, state={:?})",
        fireshot::app::contract::CONTRACT_VERSION,
        runtime.state()
    );
}
