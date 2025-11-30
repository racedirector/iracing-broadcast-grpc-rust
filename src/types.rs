use crate::broadcast::{
    CameraSetStateRequest, CameraState, CameraSwitchNumberRequest, CameraSwitchPositionRequest,
    ChatCommandMode, ChatCommandRequest, ForceFeedbackCommandMode, ForceFeedbackCommandRequest,
    PitCommandMode, PitCommandRequest, ReloadTexturesRequest, ReplayPositionMode,
    ReplaySearchMode, ReplaySearchRequest, ReplaySearchSessionTimeRequest,
    ReplaySetPlayPositionRequest, ReplaySetPlaySpeedRequest, ReplaySetStateRequest,
    TelemetryCommandMode, TelemetryCommandRequest, VideoCaptureMode, VideoCaptureRequest,
};
use iracing_broadcast::{
    BroadcastMessage, CameraState as CameraStateImpl, ChatCommandMode as ChatCommandModeImpl,
    PitCommandMode as PitCommandModeImpl, ReplayPositionMode as ReplayPositionModeImpl,
    ReplaySearchMode as ReplaySearchModeImpl, TelemetryCommandMode as TelemetryCommandModeImpl,
    VideoCaptureMode as VideoCaptureModeImpl,
};
use std::convert::TryFrom;
use tonic::Status;

impl TryFrom<TelemetryCommandMode> for TelemetryCommandModeImpl {
    type Error = Status;

    fn try_from(value: TelemetryCommandMode) -> Result<Self, Self::Error> {
        match value {
            TelemetryCommandMode::Stop => Ok(TelemetryCommandModeImpl::Stop),
            TelemetryCommandMode::Start => Ok(TelemetryCommandModeImpl::Start),
            TelemetryCommandMode::Restart => Ok(TelemetryCommandModeImpl::Restart),
            TelemetryCommandMode::Unknown => {
                Err(Status::invalid_argument("mode must be stop/start/restart"))
            }
        }
    }
}

impl TryFrom<VideoCaptureMode> for VideoCaptureModeImpl {
    type Error = Status;

    fn try_from(value: VideoCaptureMode) -> Result<Self, Self::Error> {
        match value {
            VideoCaptureMode::Start => Ok(VideoCaptureModeImpl::StartCapture),
            VideoCaptureMode::Stop => Ok(VideoCaptureModeImpl::EndCapture),
            VideoCaptureMode::Screenshot => Ok(VideoCaptureModeImpl::ScreenShot),
            VideoCaptureMode::Toggle => Ok(VideoCaptureModeImpl::ToggleCapture),
            VideoCaptureMode::ShowTimer => Ok(VideoCaptureModeImpl::ShowTimer),
            VideoCaptureMode::HideTimer => Ok(VideoCaptureModeImpl::HideTimer),
            VideoCaptureMode::Unknown => Err(Status::invalid_argument(
                "mode must be start/stop/screenshot/toggle/showtimer/hidetimer",
            )),
        }
    }
}

impl TryFrom<VideoCaptureRequest> for BroadcastMessage {
    type Error = Status;

    fn try_from(value: VideoCaptureRequest) -> Result<Self, Self::Error> {
        let mode = VideoCaptureModeImpl::try_from(value.mode())?;
        Ok(BroadcastMessage::VideoCapture(mode))
    }
}

impl TryFrom<ReloadTexturesRequest> for BroadcastMessage {
    type Error = Status;
    fn try_from(value: ReloadTexturesRequest) -> Result<Self, Self::Error> {
        Ok(match value.car_idx {
            Some(v) if v <= u8::MAX as u32 => BroadcastMessage::ReloadTextures(v as u8),
            _ => BroadcastMessage::ReloadAllTextures,
        })
    }
}

impl TryFrom<ReplayPositionMode> for ReplayPositionModeImpl {
    type Error = Status;

    fn try_from(value: ReplayPositionMode) -> Result<Self, Self::Error> {
        match value {
            ReplayPositionMode::Begin => Ok(ReplayPositionModeImpl::Begin),
            ReplayPositionMode::Current => Ok(ReplayPositionModeImpl::Current),
            ReplayPositionMode::End => Ok(ReplayPositionModeImpl::End),
            ReplayPositionMode::Unknown => Err(Status::invalid_argument(
                "mode must be begin/current/end",
            )),
        }
    }
}

impl TryFrom<ReplaySearchMode> for ReplaySearchModeImpl {
    type Error = Status;

    fn try_from(value: ReplaySearchMode) -> Result<Self, Self::Error> {
        match value {
            ReplaySearchMode::ToStart => Ok(ReplaySearchModeImpl::ToStart),
            ReplaySearchMode::ToEnd => Ok(ReplaySearchModeImpl::ToEnd),
            ReplaySearchMode::PreviousSession => Ok(ReplaySearchModeImpl::PreviousSession),
            ReplaySearchMode::NextSession => Ok(ReplaySearchModeImpl::NextSession),
            ReplaySearchMode::PreviousLap => Ok(ReplaySearchModeImpl::PreviousLap),
            ReplaySearchMode::NextLap => Ok(ReplaySearchModeImpl::NextLap),
            ReplaySearchMode::PreviousFrame => Ok(ReplaySearchModeImpl::PreviousFrame),
            ReplaySearchMode::NextFrame => Ok(ReplaySearchModeImpl::NextFrame),
            ReplaySearchMode::PreviousIncident => Ok(ReplaySearchModeImpl::PreviousIncident),
            ReplaySearchMode::NextIncident => Ok(ReplaySearchModeImpl::NextIncident),
            ReplaySearchMode::Unknown => Err(Status::invalid_argument(
                "mode must be a valid replay search mode",
            )),
        }
    }
}

impl TryFrom<ChatCommandMode> for ChatCommandModeImpl {
    type Error = Status;

    fn try_from(value: ChatCommandMode) -> Result<Self, Self::Error> {
        match value {
            ChatCommandMode::Macro => Ok(ChatCommandModeImpl::Macro),
            ChatCommandMode::BeginChat => Ok(ChatCommandModeImpl::Begin),
            ChatCommandMode::Reply => Ok(ChatCommandModeImpl::Reply),
            ChatCommandMode::Cancel => Ok(ChatCommandModeImpl::Cancel),
            ChatCommandMode::Unknown => Err(Status::invalid_argument(
                "mode must be macro/begin/reply/cancel",
            )),
        }
    }
}

impl TryFrom<CameraState> for CameraStateImpl {
    type Error = Status;

    fn try_from(value: CameraState) -> Result<Self, Self::Error> {
        match value {
            CameraState::CameraToolActive => Ok(CameraStateImpl::CAM_TOOL_ACTIVE),
            CameraState::UiHidden => Ok(CameraStateImpl::UI_HIDDEN),
            CameraState::UseAutoShotSelection => Ok(CameraStateImpl::USE_AUTO_SHOT_SELECTION),
            CameraState::UseTemporaryEdits => Ok(CameraStateImpl::USE_TEMPORARY_EDITS),
            CameraState::UseKeyAcceleration => Ok(CameraStateImpl::USE_KEY_ACCELERATION),
            CameraState::UseKey10xAcceleration => Ok(CameraStateImpl::USE_KEY_10X_ACCELERATION),
            CameraState::UseMouseAimMode => Ok(CameraStateImpl::USE_MOUSE_AIM_MODE),
            CameraState::Unknown => Err(Status::invalid_argument("state must be specified")),
        }
    }
}

impl TryFrom<ReplaySearchSessionTimeRequest> for BroadcastMessage {
    type Error = Status;

    fn try_from(value: ReplaySearchSessionTimeRequest) -> Result<Self, Self::Error> {
        let session_number = value
            .session_number
            .ok_or_else(|| Status::invalid_argument("session_number is required."))
            .and_then(|n| {
                u8::try_from(n)
                    .map_err(|_| Status::invalid_argument("session_number must fit into u8"))
            })?;

        let session_time_ms = value
            .session_time_ms
            .ok_or_else(|| Status::invalid_argument("session_time_ms is required"))?
            .round();

        if session_time_ms < 0.0 || session_time_ms > u16::MAX as f32 {
            return Err(Status::invalid_argument(
                "session_time_ms must be between 0 and 65535",
            ));
        }

        Ok(BroadcastMessage::ReplaySearchSessionTime(
            session_number,
            session_time_ms as u16,
        ))
    }
}

impl TryFrom<CameraSwitchPositionRequest> for BroadcastMessage {
    type Error = Status;

    fn try_from(value: CameraSwitchPositionRequest) -> Result<Self, Self::Error> {
        let position = u8::try_from(value.position.unwrap_or(0))
            .map_err(|_| Status::invalid_argument("position must fit into u8"))?;
        let group = u8::try_from(value.group.unwrap_or(0))
            .map_err(|_| Status::invalid_argument("group must fit into u8"))?;
        let camera = u8::try_from(value.camera.unwrap_or(0))
            .map_err(|_| Status::invalid_argument("camera must fit into u8"))?;

        Ok(BroadcastMessage::CameraSwitchPosition(
            position, group, camera,
        ))
    }
}

impl TryFrom<CameraSwitchNumberRequest> for BroadcastMessage {
    type Error = Status;

    fn try_from(value: CameraSwitchNumberRequest) -> Result<Self, Self::Error> {
        let group = u8::try_from(value.group.unwrap_or(0))
            .map_err(|_| Status::invalid_argument("group must fit into u8"))?;
        let camera = u8::try_from(value.camera.unwrap_or(0))
            .map_err(|_| Status::invalid_argument("camera must fit into u8"))?;
        let car_number = value
            .car_number
            .ok_or_else(|| Status::invalid_argument("car_number is required"))?;
        let car_number: &'static str = Box::leak(car_number.into_boxed_str());

        Ok(BroadcastMessage::CameraSwitchNumber(
            car_number, group, camera,
        ))
    }
}

impl TryFrom<CameraSetStateRequest> for BroadcastMessage {
    type Error = Status;

    fn try_from(value: CameraSetStateRequest) -> Result<Self, Self::Error> {
        let state = CameraStateImpl::try_from(value.state())?;
        Ok(BroadcastMessage::CameraSetState(state))
    }
}

impl TryFrom<ReplaySetPlaySpeedRequest> for BroadcastMessage {
    type Error = Status;

    fn try_from(value: ReplaySetPlaySpeedRequest) -> Result<Self, Self::Error> {
        let speed = value
            .speed
            .ok_or_else(|| Status::invalid_argument("speed is required"))?;
        let speed =
            u8::try_from(speed).map_err(|_| Status::invalid_argument("speed must fit into u8"))?;
        let slow_motion = value.is_slow_motion.unwrap_or(false);
        Ok(BroadcastMessage::ReplaySetPlaySpeed(speed, slow_motion))
    }
}

impl TryFrom<ReplaySetPlayPositionRequest> for BroadcastMessage {
    type Error = Status;

    fn try_from(value: ReplaySetPlayPositionRequest) -> Result<Self, Self::Error> {
        let mode = ReplayPositionModeImpl::try_from(value.mode())?;
        let frame = value
            .frame
            .ok_or_else(|| Status::invalid_argument("frame is required"))?;
        let frame =
            u16::try_from(frame).map_err(|_| Status::invalid_argument("frame must fit into u16"))?;
        Ok(BroadcastMessage::ReplaySetPlayPosition(mode, frame))
    }
}

impl TryFrom<ReplaySearchRequest> for BroadcastMessage {
    type Error = Status;

    fn try_from(value: ReplaySearchRequest) -> Result<Self, Self::Error> {
        let mode = ReplaySearchModeImpl::try_from(value.mode())?;
        Ok(BroadcastMessage::ReplaySearch(mode))
    }
}

impl TryFrom<ReplaySetStateRequest> for BroadcastMessage {
    type Error = Status;

    fn try_from(value: ReplaySetStateRequest) -> Result<Self, Self::Error> {
        match value.state() {
            crate::broadcast::ReplayStateMode::Unknown => Err(Status::invalid_argument(
                "state must be set to a valid value",
            )),
            _ => Ok(BroadcastMessage::ReplaySetState),
        }
    }
}

impl TryFrom<ChatCommandRequest> for BroadcastMessage {
    type Error = Status;

    fn try_from(value: ChatCommandRequest) -> Result<Self, Self::Error> {
        match value.mode() {
            ChatCommandMode::Macro => {
                let macro_number = value
                    .r#macro
                    .ok_or_else(|| Status::invalid_argument("macro is required for macro mode"))?;
                let macro_number = u8::try_from(macro_number)
                    .map_err(|_| Status::invalid_argument("macro must fit into u8"))?;
                Ok(BroadcastMessage::ChatCommandMacro(macro_number))
            }
            mode => {
                let mode = ChatCommandModeImpl::try_from(mode)?;
                Ok(BroadcastMessage::ChatCommand(mode))
            }
        }
    }
}

fn pit_value_to_u8(value: Option<f32>, field: &str) -> Result<u8, Status> {
    let value = value.ok_or_else(|| Status::invalid_argument(field))?.round();
    if !(0.0..=u8::MAX as f32).contains(&value) {
        Err(Status::invalid_argument(format!("{} must be between 0 and 255", field)))
    } else {
        Ok(value as u8)
    }
}

impl TryFrom<PitCommandRequest> for BroadcastMessage {
    type Error = Status;

    fn try_from(value: PitCommandRequest) -> Result<Self, Self::Error> {
        let mode = match value.mode() {
            PitCommandMode::Unknown => {
                return Err(Status::invalid_argument("mode must be specified"));
            }
            PitCommandMode::Clear => PitCommandModeImpl::Clear,
            PitCommandMode::TearOff => PitCommandModeImpl::Tearoff,
            PitCommandMode::Fuel => PitCommandModeImpl::Fuel(pit_value_to_u8(
                value.value,
                "fuel value must be provided",
            )?),
            PitCommandMode::LfTire => PitCommandModeImpl::LF(pit_value_to_u8(
                value.value,
                "lf_tire value must be provided",
            )?),
            PitCommandMode::RfTire => PitCommandModeImpl::RF(pit_value_to_u8(
                value.value,
                "rf_tire value must be provided",
            )?),
            PitCommandMode::LrTire => PitCommandModeImpl::LR(pit_value_to_u8(
                value.value,
                "lr_tire value must be provided",
            )?),
            PitCommandMode::RrTire => PitCommandModeImpl::RR(pit_value_to_u8(
                value.value,
                "rr_tire value must be provided",
            )?),
            PitCommandMode::ClearTires => PitCommandModeImpl::ClearTires,
            PitCommandMode::FastRepair => PitCommandModeImpl::FastRepair,
            PitCommandMode::ClearTearOff => PitCommandModeImpl::ClearTearoff,
            PitCommandMode::ClearFastRepair => PitCommandModeImpl::ClearFastRepair,
            PitCommandMode::ClearFuel => PitCommandModeImpl::ClearFuel,
        };

        Ok(BroadcastMessage::PitCommand(mode))
    }
}

impl TryFrom<TelemetryCommandRequest> for BroadcastMessage {
    type Error = Status;

    fn try_from(value: TelemetryCommandRequest) -> Result<Self, Self::Error> {
        let mode = TelemetryCommandModeImpl::try_from(value.mode())?;
        Ok(BroadcastMessage::TelemetryCommand(mode))
    }
}

impl TryFrom<ForceFeedbackCommandRequest> for BroadcastMessage {
    type Error = Status;

    fn try_from(value: ForceFeedbackCommandRequest) -> Result<Self, Self::Error> {
        match value.mode() {
            ForceFeedbackCommandMode::MaxForce => {
                let val = value
                    .value
                    .ok_or_else(|| Status::invalid_argument("value is required for max_force"))?;
                let scaled = val.max(0.0).min(u16::MAX as f32).round() as u16;
                Ok(BroadcastMessage::FFBCommand(scaled))
            }
            ForceFeedbackCommandMode::Unknown => Err(Status::invalid_argument(
                "mode must be max_force",
            )),
        }
    }
}
