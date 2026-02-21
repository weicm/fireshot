fn main() {
    let runtime = fireshot::app::runtime::AppRuntime::new();
    println!(
        "Fireshot stage1 foundation (contract={}, state={:?})",
        fireshot::app::contract::CONTRACT_VERSION,
        runtime.state()
    );
}
