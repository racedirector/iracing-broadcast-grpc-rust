use clap::{ArgAction, Parser};
use iracing_broadcast_grpc_service::{BroadcastService, reflection_service};
use std::net::{IpAddr, SocketAddr};
use tonic::transport::Server;

#[derive(Debug, Parser)]
#[command(
    name = "iracing-broadcast-grpc-server",
    author,
    version,
    about = "gRPC server exposing the iRacing broadcast controls"
)]
struct Cli {
    /// Interface to bind to (IPv4 or IPv6)
    #[arg(long, default_value = "::1", value_name = "HOST")]
    host: IpAddr,

    /// Port to listen on
    #[arg(long, default_value_t = 50051, value_name = "PORT")]
    port: u16,

    /// Disable the gRPC reflection service
    #[arg(long, action = ArgAction::SetTrue)]
    no_reflection: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Cli::parse();
    let addr = SocketAddr::new(args.host, args.port);

    let reflection = if args.no_reflection {
        None
    } else {
        Some(reflection_service()?)
    };

    let broadcast_service = BroadcastService::default().into_server();

    let mut router = Server::builder().add_service(broadcast_service);
    if let Some(reflection_service) = reflection {
        router = router.add_service(reflection_service);
    }

    router.serve(addr).await?;

    println!("Server is running on {}", addr);

    Ok(())
}
