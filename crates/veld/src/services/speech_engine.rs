use vel_api_types::{
    AppleDuplexVoiceEventsRequestData, AppleDuplexVoiceEventsResponseData, SpeechTransitionData,
};
use vel_core::{
    ConversationId, SpeechAudioBufferDescriptor, SpeechClientEvent, SpeechClientSurface,
    SpeechEngineState, SpeechTransition, SpeechTurnState,
};

#[derive(Debug, Clone)]
pub struct SpeechEngineSession {
    state: SpeechEngineState,
    transitions: Vec<SpeechTransition>,
}

impl SpeechEngineSession {
    pub fn new(surface: SpeechClientSurface, conversation_id: Option<ConversationId>) -> Self {
        let mut session = Self {
            state: SpeechEngineState::default(),
            transitions: Vec::new(),
        };
        session.apply(SpeechClientEvent::StartListening {
            surface,
            conversation_id,
        });
        session
    }

    pub fn state(&self) -> &SpeechEngineState {
        &self.state
    }

    pub fn transitions(&self) -> &[SpeechTransition] {
        &self.transitions
    }

    pub fn apply(&mut self, event: SpeechClientEvent) -> &SpeechTransition {
        let transition = self.state.apply(event);
        self.transitions.push(transition);
        self.transitions
            .last()
            .expect("transition was just appended")
    }

    pub fn ingest_fake_audio(
        &mut self,
        buffer: SpeechAudioBufferDescriptor,
        partial_transcript: Option<&str>,
    ) {
        self.apply(SpeechClientEvent::AudioInput { buffer });
        if let Some(text) = partial_transcript {
            self.apply(SpeechClientEvent::PartialTranscript {
                text: text.to_string(),
            });
        }
    }

    pub fn finalize_user_turn(&mut self, transcript: &str) {
        self.apply(SpeechClientEvent::FinalTranscript {
            text: transcript.to_string(),
        });
        self.apply(SpeechClientEvent::AssistantStarted);
    }

    pub fn start_assistant_playback(&mut self) {
        self.apply(SpeechClientEvent::AssistantPlaybackStarted);
    }

    pub fn cancel(&mut self) {
        self.apply(SpeechClientEvent::Cancel);
    }

    pub fn recover(&mut self) {
        self.apply(SpeechClientEvent::Recover);
    }

    pub fn finish(&mut self) {
        self.apply(SpeechClientEvent::Finish);
    }

    pub fn current_turn_state(&self) -> SpeechTurnState {
        self.state.turn_state
    }

    pub fn output_flush_count(&self) -> usize {
        self.transitions
            .iter()
            .filter(|transition| transition.requires_output_flush)
            .count()
    }
}

pub fn apply_apple_duplex_events(
    request: AppleDuplexVoiceEventsRequestData,
) -> AppleDuplexVoiceEventsResponseData {
    let mut state = SpeechEngineState::default();
    let transitions: Vec<SpeechTransition> = request
        .events
        .into_iter()
        .map(|event| state.apply(event.into()))
        .collect();
    let requires_output_flush = transitions
        .iter()
        .any(|transition| transition.requires_output_flush);

    AppleDuplexVoiceEventsResponseData {
        state: state.into(),
        transitions: transitions
            .into_iter()
            .map(SpeechTransitionData::from)
            .collect(),
        requires_output_flush,
    }
}

#[cfg(test)]
mod tests {
    use super::{apply_apple_duplex_events, SpeechEngineSession};
    use vel_api_types::{
        AppleDuplexVoiceEventsRequestData, SpeechAudioBufferDescriptorData, SpeechAudioFormatData,
        SpeechClientEventData, SpeechClientSurfaceData, SpeechSampleFormatData,
        SpeechTurnStateData,
    };
    use vel_core::{
        ConversationId, SpeechAudioBufferDescriptor, SpeechAudioFormat, SpeechClientSurface,
        SpeechSampleFormat, SpeechTurnState,
    };

    fn pcm_buffer(sequence_id: u64) -> SpeechAudioBufferDescriptor {
        SpeechAudioBufferDescriptor {
            sequence_id,
            frame_count: 480,
            format: SpeechAudioFormat {
                sample_rate_hz: 16_000,
                channels: 1,
                sample_format: SpeechSampleFormat::Pcm16,
            },
        }
    }

    #[test]
    fn speech_engine_session_drives_fake_audio_and_transcript_events() {
        let mut session = SpeechEngineSession::new(
            SpeechClientSurface::DesktopHarness,
            Some(ConversationId::from("conv_duplex".to_string())),
        );

        session.ingest_fake_audio(pcm_buffer(1), Some("what now"));
        assert_eq!(session.current_turn_state(), SpeechTurnState::UserSpeaking);
        assert_eq!(
            session.state().last_partial_transcript.as_deref(),
            Some("what now")
        );

        session.finalize_user_turn("what matters now");
        assert_eq!(
            session.current_turn_state(),
            SpeechTurnState::AssistantThinking
        );
        assert_eq!(
            session.state().final_transcript.as_deref(),
            Some("what matters now")
        );
        assert_eq!(session.transitions().len(), 5);
    }

    #[test]
    fn speech_engine_session_records_barge_in_flush_evidence() {
        let mut session = SpeechEngineSession::new(SpeechClientSurface::Ios, None);
        session.finalize_user_turn("brief me");
        session.start_assistant_playback();

        session.ingest_fake_audio(pcm_buffer(2), Some("stop"));
        assert_eq!(session.current_turn_state(), SpeechTurnState::UserSpeaking);
        assert_eq!(session.output_flush_count(), 1);
        assert_eq!(session.state().interrupted_generation, 1);
        assert!(session
            .transitions()
            .iter()
            .any(|transition| transition.to == SpeechTurnState::Interrupted));
    }

    #[test]
    fn speech_engine_session_supports_cancel_recover_and_finish() {
        let mut session = SpeechEngineSession::new(SpeechClientSurface::WatchProxy, None);
        session.finalize_user_turn("cancel this");

        session.cancel();
        assert_eq!(session.current_turn_state(), SpeechTurnState::Cancelled);
        assert_eq!(session.output_flush_count(), 1);

        session.recover();
        assert_eq!(session.current_turn_state(), SpeechTurnState::Recovering);

        session.finish();
        assert_eq!(session.current_turn_state(), SpeechTurnState::Terminal);
    }

    #[test]
    fn apple_duplex_event_batch_returns_state_and_flush_evidence() {
        let response = apply_apple_duplex_events(AppleDuplexVoiceEventsRequestData {
            events: vec![
                SpeechClientEventData::StartListening {
                    surface: SpeechClientSurfaceData::Ios,
                    conversation_id: Some("conv_ios_duplex".to_string()),
                },
                SpeechClientEventData::FinalTranscript {
                    text: "brief me".to_string(),
                },
                SpeechClientEventData::AssistantPlaybackStarted,
                SpeechClientEventData::AudioInput {
                    buffer: SpeechAudioBufferDescriptorData {
                        sequence_id: 1,
                        frame_count: 480,
                        format: SpeechAudioFormatData {
                            sample_rate_hz: 16_000,
                            channels: 1,
                            sample_format: SpeechSampleFormatData::Pcm16,
                        },
                    },
                },
                SpeechClientEventData::PartialTranscript {
                    text: "stop".to_string(),
                },
            ],
        });

        assert_eq!(response.state.turn_state, SpeechTurnStateData::UserSpeaking);
        assert_eq!(
            response.state.conversation_id.as_deref(),
            Some("conv_ios_duplex")
        );
        assert_eq!(response.state.interrupted_generation, 1);
        assert!(response.requires_output_flush);
        assert!(response.transitions.iter().any(|transition| transition.to
            == SpeechTurnStateData::Interrupted
            && transition.requires_output_flush));
    }
}
