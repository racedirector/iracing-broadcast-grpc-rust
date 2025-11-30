use broadcast::{
    CameraSwitchNumberRequest, CameraSwitchNumberResponse, CameraSwitchPositionRequest,
    CameraSwitchPositionResponse, ReloadTexturesRequest, ReloadTexturesResponse, VideoCaptureRequest, VideoCaptureResponse
    broadcast_server::{Broadcast, BroadcastServer},
};
use tonic::{Request, Response, Status, transport::Server};
use iracing_broadcast::{BroadcastMessage, Client, VideoCaptureMode};

pub mod broadcast {
    tonic::include_proto!("iracing.broadcast"); // The string specified here must match the proto package name
}

#[derive(Debug, Default)]
pub struct BroadcastService {
    broadcast_client: Client;
}

impl BroadcastService {
    pub fn new() {
        let broadcast_client = Client::new().expect("Could not instantiate broadcast client")

        Self { broadcast_client }
    }
}

#[tonic::async_trait]
impl Broadcast for BroadcastService {
    async fn camera_switch_position(&self, request: Request<CameraSwitchPositionRequest>) -> Response<CameraSwitchPositionResponse> {
        let r = request.into_inner();
        let position = match r.position {
            Some(p) => p,
            None => 0
        }

        let group = match r.group {
            Some(g) => g,
            None => 0
        }

        let camera = match r.camera {
            Some(c) => c,
            None => 0
        }

        let _ = self.broadcast_client.send_message(BroadcastMessage::CameraSwitchPosition(position, group, camera));

        Response::new(broadcast::CameraSwitchPositionResponse {
            car_index: position,
            group: group,
            camera: camera,
        })
    }

    async fn reload_textures(&self, request: Request<ReloadTexturesRequest>) -> Response<ReloadTexturesResponse> {
        let r = request.into_inner();

        let message = match r.car_idx {
            Some(c) => BroadcastMessage::ReloadTextures(c),
            None => BroadcastMessage::ReloadAllTextures
        }

        let _ = self.broadcast_client.send_message(message);

        Response::new(broadcast::ReloadTexturesResponse)
    }

    async fn video_capture(&self, request: Request<VideoCaptureRequest>) -> Response<VideoCaptureResponse> {
        let r = request.into_inner();

        let mode_value = match r.mode {
            Some(m) => m,
            None => 0
        }

        let _ = self.broadcast_client.send_message(BroadcastMessage::VideoCapture(mode_value.into()));

        Response::new(broadcast::VideoCaptureResponse)
    }
};
