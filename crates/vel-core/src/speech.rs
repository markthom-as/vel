use serde::{Deserialize, Serialize};

use crate::ConversationId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeechClientSurface {
    Ios,
    WatchProxy,
    DesktopHarness,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeechSampleFormat {
    Pcm16,
    F32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeechAudioFormat {
    pub sample_rate_hz: u32,
    pub channels: u16,
    pub sample_format: SpeechSampleFormat,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeechAudioBufferDescriptor {
    pub sequence_id: u64,
    pub frame_count: u32,
    pub format: SpeechAudioFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeechTurnState {
    Idle,
    Listening,
    UserSpeaking,
    AssistantThinking,
    AssistantSpeaking,
    Interrupted,
    Cancelled,
    Recovering,
    Terminal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeechClientEvent {
    StartListening {
        surface: SpeechClientSurface,
        conversation_id: Option<ConversationId>,
    },
    AudioInput {
        buffer: SpeechAudioBufferDescriptor,
    },
    PartialTranscript {
        text: String,
    },
    FinalTranscript {
        text: String,
    },
    AssistantStarted,
    AssistantPlaybackStarted,
    BargeIn,
    Cancel,
    Recover,
    Finish,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeechTransition {
    pub from: SpeechTurnState,
    pub to: SpeechTurnState,
    pub event: SpeechClientEvent,
    pub requires_output_flush: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeechEngineState {
    pub turn_state: SpeechTurnState,
    pub surface: Option<SpeechClientSurface>,
    pub conversation_id: Option<ConversationId>,
    pub last_partial_transcript: Option<String>,
    pub final_transcript: Option<String>,
    pub interrupted_generation: u64,
}

impl Default for SpeechEngineState {
    fn default() -> Self {
        Self {
            turn_state: SpeechTurnState::Idle,
            surface: None,
            conversation_id: None,
            last_partial_transcript: None,
            final_transcript: None,
            interrupted_generation: 0,
        }
    }
}

impl SpeechEngineState {
    pub fn apply(&mut self, event: SpeechClientEvent) -> SpeechTransition {
        let from = self.turn_state;
        let mut requires_output_flush = false;
        let next = match &event {
            SpeechClientEvent::StartListening {
                surface,
                conversation_id,
            } => {
                self.surface = Some(*surface);
                self.conversation_id = conversation_id.clone();
                self.last_partial_transcript = None;
                self.final_transcript = None;
                SpeechTurnState::Listening
            }
            SpeechClientEvent::AudioInput { .. } => match self.turn_state {
                SpeechTurnState::Idle | SpeechTurnState::Recovering => SpeechTurnState::Listening,
                SpeechTurnState::AssistantSpeaking => {
                    requires_output_flush = true;
                    self.interrupted_generation += 1;
                    SpeechTurnState::Interrupted
                }
                current => current,
            },
            SpeechClientEvent::PartialTranscript { text } => {
                self.last_partial_transcript = Some(text.clone());
                match self.turn_state {
                    SpeechTurnState::AssistantSpeaking => {
                        requires_output_flush = true;
                        self.interrupted_generation += 1;
                        SpeechTurnState::Interrupted
                    }
                    SpeechTurnState::Terminal | SpeechTurnState::Cancelled => self.turn_state,
                    _ => SpeechTurnState::UserSpeaking,
                }
            }
            SpeechClientEvent::FinalTranscript { text } => {
                self.final_transcript = Some(text.clone());
                self.last_partial_transcript = None;
                match self.turn_state {
                    SpeechTurnState::Terminal | SpeechTurnState::Cancelled => self.turn_state,
                    _ => SpeechTurnState::AssistantThinking,
                }
            }
            SpeechClientEvent::AssistantStarted => match self.turn_state {
                SpeechTurnState::Terminal | SpeechTurnState::Cancelled => self.turn_state,
                _ => SpeechTurnState::AssistantThinking,
            },
            SpeechClientEvent::AssistantPlaybackStarted => match self.turn_state {
                SpeechTurnState::Terminal | SpeechTurnState::Cancelled => self.turn_state,
                _ => SpeechTurnState::AssistantSpeaking,
            },
            SpeechClientEvent::BargeIn => {
                if self.turn_state == SpeechTurnState::AssistantSpeaking {
                    requires_output_flush = true;
                    self.interrupted_generation += 1;
                    SpeechTurnState::Interrupted
                } else {
                    self.turn_state
                }
            }
            SpeechClientEvent::Cancel => {
                requires_output_flush = matches!(
                    self.turn_state,
                    SpeechTurnState::AssistantThinking | SpeechTurnState::AssistantSpeaking
                );
                SpeechTurnState::Cancelled
            }
            SpeechClientEvent::Recover => match self.turn_state {
                SpeechTurnState::Interrupted | SpeechTurnState::Cancelled => {
                    SpeechTurnState::Recovering
                }
                current => current,
            },
            SpeechClientEvent::Finish => SpeechTurnState::Terminal,
        };

        self.turn_state = next;
        SpeechTransition {
            from,
            to: next,
            event,
            requires_output_flush,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        SpeechAudioBufferDescriptor, SpeechAudioFormat, SpeechClientEvent, SpeechClientSurface,
        SpeechEngineState, SpeechSampleFormat, SpeechTurnState,
    };
    use crate::ConversationId;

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
    fn speech_engine_tracks_listening_and_transcript_turns() {
        let conversation_id = ConversationId::from("conv_voice".to_string());
        let mut state = SpeechEngineState::default();

        let transition = state.apply(SpeechClientEvent::StartListening {
            surface: SpeechClientSurface::Ios,
            conversation_id: Some(conversation_id.clone()),
        });
        assert_eq!(transition.from, SpeechTurnState::Idle);
        assert_eq!(transition.to, SpeechTurnState::Listening);
        assert_eq!(state.conversation_id, Some(conversation_id));

        let transition = state.apply(SpeechClientEvent::PartialTranscript {
            text: "what matters".to_string(),
        });
        assert_eq!(transition.to, SpeechTurnState::UserSpeaking);
        assert_eq!(
            state.last_partial_transcript.as_deref(),
            Some("what matters")
        );

        let transition = state.apply(SpeechClientEvent::FinalTranscript {
            text: "what matters now".to_string(),
        });
        assert_eq!(transition.to, SpeechTurnState::AssistantThinking);
        assert_eq!(state.last_partial_transcript, None);
        assert_eq!(state.final_transcript.as_deref(), Some("what matters now"));
    }

    #[test]
    fn speech_engine_marks_barge_in_as_interruption_that_flushes_output() {
        let mut state = SpeechEngineState::default();
        state.apply(SpeechClientEvent::StartListening {
            surface: SpeechClientSurface::WatchProxy,
            conversation_id: None,
        });
        state.apply(SpeechClientEvent::FinalTranscript {
            text: "brief me".to_string(),
        });
        state.apply(SpeechClientEvent::AssistantPlaybackStarted);

        let transition = state.apply(SpeechClientEvent::AudioInput {
            buffer: pcm_buffer(7),
        });
        assert_eq!(transition.from, SpeechTurnState::AssistantSpeaking);
        assert_eq!(transition.to, SpeechTurnState::Interrupted);
        assert!(transition.requires_output_flush);
        assert_eq!(state.interrupted_generation, 1);
    }

    #[test]
    fn speech_engine_supports_cancel_recover_and_terminal_paths() {
        let mut state = SpeechEngineState::default();
        state.apply(SpeechClientEvent::StartListening {
            surface: SpeechClientSurface::DesktopHarness,
            conversation_id: None,
        });
        state.apply(SpeechClientEvent::FinalTranscript {
            text: "cancel this".to_string(),
        });

        let transition = state.apply(SpeechClientEvent::Cancel);
        assert_eq!(transition.to, SpeechTurnState::Cancelled);
        assert!(transition.requires_output_flush);

        let transition = state.apply(SpeechClientEvent::Recover);
        assert_eq!(transition.from, SpeechTurnState::Cancelled);
        assert_eq!(transition.to, SpeechTurnState::Recovering);

        let transition = state.apply(SpeechClientEvent::Finish);
        assert_eq!(transition.to, SpeechTurnState::Terminal);
    }
}
