fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_build::configure()
        .build_server(true) // generate server traits
        .build_client(false) // skip clients if you only want server
        .compile(
            &["proto/iracing/broadcast.proto"], // path inside your crate
        )?;

    Ok(())
}
