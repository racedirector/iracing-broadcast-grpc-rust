use broadcast::{
    CameraSwitchNumberRequest, CameraSwitchNumberResponse, CameraSwitchPositionRequest,
    CameraSwitchPositionResponse, ReloadTexturesRequest, ReloadTexturesResponse,
    VideoCaptureRequest, VideoCaptureResponse,
    broadcast_server::{Broadcast, BroadcastServer},
};
use iracing_broadcast::{BroadcastMessage, Client};
use tonic::{Request, Response, Status, transport::Server};

pub mod broadcast {
    tonic::include_proto!("iracing.broadcast");

    pub(crate) const FILE_DESCRIPTOR_SET: &[u8] =
        tonic::include_file_descriptor_set!("iracing-broadcast");
}

mod types;

#[derive(Debug)]
pub struct BroadcastService {
    broadcast_client: Client,
}

impl BroadcastService {
    fn send_message(&self, message: BroadcastMessage) -> Result<(), Status> {
        match self.broadcast_client.send_message(message) {
            Ok(_) => Ok(()),
            Err(e) => Err(Status::internal(e.to_string())),
        }
    }
}

impl Default for BroadcastService {
    fn default() -> Self {
        let broadcast_client = Client::new().expect("Could not instantiate broadcast client");
        Self { broadcast_client }
    }
}

#[tonic::async_trait]
impl Broadcast for BroadcastService {
    async fn get_available_cameras(
        &self,
        _request: Request<()>,
    ) -> Result<Response<broadcast::GetAvailableCamerasResponse>, Status> {
        Err(Status::unavailable(
            "GetAvailableCameras is unavailable on this server.",
        ))
    }

    async fn camera_switch_position(
        &self,
        request: Request<CameraSwitchPositionRequest>,
    ) -> Result<Response<CameraSwitchPositionResponse>, Status> {
        self.send_message(BroadcastMessage::try_from(request.into_inner())?)?;
        Ok(Response::new(broadcast::CameraSwitchPositionResponse {}))
    }

    async fn camera_switch_number(
        &self,
        request: Request<CameraSwitchNumberRequest>,
    ) -> Result<Response<CameraSwitchNumberResponse>, Status> {
        self.send_message(BroadcastMessage::try_from(request.into_inner())?)?;
        Ok(Response::new(broadcast::CameraSwitchNumberResponse {}))
    }

    async fn camera_set_state(
        &self,
        request: Request<broadcast::CameraSetStateRequest>,
    ) -> Result<Response<broadcast::CameraSetStateResponse>, Status> {
        self.send_message(BroadcastMessage::try_from(request.into_inner())?)?;
        Ok(Response::new(broadcast::CameraSetStateResponse {}))
    }

    async fn replay_set_play_speed(
        &self,
        request: Request<broadcast::ReplaySetPlaySpeedRequest>,
    ) -> Result<Response<broadcast::ReplaySetPlaySpeedResponse>, Status> {
        self.send_message(BroadcastMessage::try_from(request.into_inner())?)?;
        Ok(Response::new(broadcast::ReplaySetPlaySpeedResponse {}))
    }

    async fn replay_set_play_position(
        &self,
        request: Request<broadcast::ReplaySetPlayPositionRequest>,
    ) -> Result<Response<broadcast::ReplaySetPlayPositionResponse>, Status> {
        self.send_message(BroadcastMessage::try_from(request.into_inner())?)?;
        Ok(Response::new(broadcast::ReplaySetPlayPositionResponse {}))
    }

    async fn replay_search(
        &self,
        request: Request<broadcast::ReplaySearchRequest>,
    ) -> Result<Response<broadcast::ReplaySearchResponse>, Status> {
        self.send_message(BroadcastMessage::try_from(request.into_inner())?)?;
        Ok(Response::new(broadcast::ReplaySearchResponse {}))
    }

    async fn replay_set_state(
        &self,
        request: Request<broadcast::ReplaySetStateRequest>,
    ) -> Result<Response<broadcast::ReplaySetStateResponse>, Status> {
        self.send_message(BroadcastMessage::try_from(request.into_inner())?)?;
        Ok(Response::new(broadcast::ReplaySetStateResponse {}))
    }

    async fn chat_command(
        &self,
        request: Request<broadcast::ChatCommandRequest>,
    ) -> Result<Response<broadcast::ChatCommandResponse>, Status> {
        self.send_message(BroadcastMessage::try_from(request.into_inner())?)?;
        Ok(Response::new(broadcast::ChatCommandResponse {}))
    }

    async fn pit_command(
        &self,
        request: Request<broadcast::PitCommandRequest>,
    ) -> Result<Response<broadcast::PitCommandResponse>, Status> {
        self.send_message(BroadcastMessage::try_from(request.into_inner())?)?;
        Ok(Response::new(broadcast::PitCommandResponse {}))
    }

    async fn pit_command_stream(
        &self,
        _request: Request<tonic::Streaming<broadcast::PitCommandRequest>>,
    ) -> Result<Response<broadcast::PitCommandResponse>, Status> {
        Err(Status::unavailable(
            "Pit command streams are unavailable on this server.",
        ))
    }

    async fn telemetry_command(
        &self,
        request: Request<broadcast::TelemetryCommandRequest>,
    ) -> Result<Response<broadcast::TelemetryCommandResponse>, Status> {
        self.send_message(BroadcastMessage::try_from(request.into_inner())?)?;
        Ok(Response::new(broadcast::TelemetryCommandResponse {}))
    }

    async fn force_feedback_command(
        &self,
        request: Request<broadcast::ForceFeedbackCommandRequest>,
    ) -> Result<Response<broadcast::ForceFeedbackCommandResponse>, Status> {
        self.send_message(BroadcastMessage::try_from(request.into_inner())?)?;
        Ok(Response::new(broadcast::ForceFeedbackCommandResponse {}))
    }

    async fn replay_search_session_time(
        &self,
        request: Request<broadcast::ReplaySearchSessionTimeRequest>,
    ) -> Result<Response<broadcast::ReplaySearchSessionTimeResponse>, Status> {
        self.send_message(BroadcastMessage::try_from(request.into_inner())?)?;
        Ok(Response::new(broadcast::ReplaySearchSessionTimeResponse {}))
    }

    async fn reload_textures(
        &self,
        request: Request<ReloadTexturesRequest>,
    ) -> Result<Response<ReloadTexturesResponse>, Status> {
        self.send_message(BroadcastMessage::try_from(request.into_inner())?)?;
        Ok(Response::new(broadcast::ReloadTexturesResponse {}))
    }

    async fn video_capture(
        &self,
        request: Request<VideoCaptureRequest>,
    ) -> Result<Response<VideoCaptureResponse>, Status> {
        self.send_message(BroadcastMessage::try_from(request.into_inner())?)?;
        Ok(Response::new(broadcast::VideoCaptureResponse {}))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let reflection_service = tonic_reflection::server::Builder::configure()
        .register_encoded_file_descriptor_set(broadcast::FILE_DESCRIPTOR_SET)
        .build_v1alpha()
        .unwrap();

    let addr = "[::1]:50051".parse()?;
    let broadcast_service = BroadcastService::default();

    Server::builder()
        .add_service(reflection_service)
        .add_service(BroadcastServer::new(broadcast_service))
        .serve(addr)
        .await?;

    println!("Server is running on {}", addr);

    Ok(())
}
