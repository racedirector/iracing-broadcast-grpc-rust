fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::configure()
        .build_server(true) // generate server traits
        .build_client(true)
        .compile_protos(&["proto/iracing/broadcast.proto"], &["proto"])?;

    Ok(())
}
