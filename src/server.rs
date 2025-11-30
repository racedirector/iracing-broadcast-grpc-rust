use tonic::{Request, Response, Status, transport::Server};

pub mod broadcast {
    tonic::include_proto!("iracing/broadcast"); // The string specified here must match the proto package name
}
