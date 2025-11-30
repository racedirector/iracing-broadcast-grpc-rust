use broadcast::broadcast_server::Broadcast;
use iracing_broadcast::{BroadcastMessage, Client};
use tonic::{Request, Response, Status};

pub mod broadcast {
    tonic::include_proto!("iracing.broadcast");

    pub const FILE_DESCRIPTOR_SET: &[u8] = tonic::include_file_descriptor_set!("iracing-broadcast");
}

pub mod types;

#[derive(Debug)]
pub struct BroadcastService {
    broadcast_client: Client,
}

impl BroadcastService {
    pub fn new() -> Self {
        let broadcast_client = Client::new().expect("Could not instantiate broadcast client");
        Self { broadcast_client }
    }

    pub fn with_client(broadcast_client: Client) -> Self {
        Self { broadcast_client }
    }

    pub fn into_server(self) -> broadcast::broadcast_server::BroadcastServer<Self> {
        broadcast::broadcast_server::BroadcastServer::new(self)
    }

    fn send_message(&self, message: BroadcastMessage) -> Result<(), Status> {
        match self.broadcast_client.send_message(message) {
            Ok(_) => Ok(()),
            Err(e) => Err(Status::internal(e.to_string())),
        }
    }
}

impl Default for BroadcastService {
    fn default() -> Self {
        Self::new()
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
        request: Request<broadcast::CameraSwitchPositionRequest>,
    ) -> Result<Response<broadcast::CameraSwitchPositionResponse>, Status> {
        self.send_message(BroadcastMessage::try_from(request.into_inner())?)?;
        Ok(Response::new(broadcast::CameraSwitchPositionResponse {}))
    }

    async fn camera_switch_number(
        &self,
        request: Request<broadcast::CameraSwitchNumberRequest>,
    ) -> Result<Response<broadcast::CameraSwitchNumberResponse>, Status> {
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
        request: Request<broadcast::ReloadTexturesRequest>,
    ) -> Result<Response<broadcast::ReloadTexturesResponse>, Status> {
        self.send_message(BroadcastMessage::try_from(request.into_inner())?)?;
        Ok(Response::new(broadcast::ReloadTexturesResponse {}))
    }

    async fn video_capture(
        &self,
        request: Request<broadcast::VideoCaptureRequest>,
    ) -> Result<Response<broadcast::VideoCaptureResponse>, Status> {
        self.send_message(BroadcastMessage::try_from(request.into_inner())?)?;
        Ok(Response::new(broadcast::VideoCaptureResponse {}))
    }
}

pub fn reflection_service() -> Result<
    tonic_reflection::server::v1alpha::ServerReflectionServer<
        impl tonic_reflection::server::v1alpha::ServerReflection,
    >,
    tonic_reflection::server::Error,
> {
    tonic_reflection::server::Builder::configure()
        .register_encoded_file_descriptor_set(broadcast::FILE_DESCRIPTOR_SET)
        .build_v1alpha()
}

pub fn reflection_builder() -> tonic_reflection::server::Builder<'static> {
    let mut builder = tonic_reflection::server::Builder::configure();
    builder = builder.register_encoded_file_descriptor_set(broadcast::FILE_DESCRIPTOR_SET);
    builder
}

pub use broadcast::broadcast_server::BroadcastServer;
