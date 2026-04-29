use vel_core::{
    ConversationId, SpeechAudioBufferDescriptor, SpeechAudioFormat, SpeechClientSurface,
    SpeechSampleFormat, SpeechTurnState,
};
use veld::services::speech_engine::SpeechEngineSession;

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
fn duplex_fake_audio_harness_proves_barge_in_and_thread_continuity() {
    let conversation_id = ConversationId::from("conv_phase7_duplex".to_string());
    let mut session = SpeechEngineSession::new(
        SpeechClientSurface::DesktopHarness,
        Some(conversation_id.clone()),
    );

    session.ingest_fake_audio(pcm_buffer(1), Some("what should I do"));
    session.finalize_user_turn("what should I do next");
    session.start_assistant_playback();
    session.ingest_fake_audio(pcm_buffer(2), Some("stop"));

    assert_eq!(session.state().conversation_id, Some(conversation_id));
    assert_eq!(session.current_turn_state(), SpeechTurnState::UserSpeaking);
    assert_eq!(session.output_flush_count(), 1);
    assert_eq!(session.state().interrupted_generation, 1);
    assert!(session
        .transitions()
        .iter()
        .any(|transition| transition.to == SpeechTurnState::Interrupted));
    assert!(session.transitions().iter().any(|transition| {
        transition.from == SpeechTurnState::AssistantSpeaking
            && transition.to == SpeechTurnState::Interrupted
            && transition.requires_output_flush
    }));
}

#[test]
fn duplex_fake_audio_harness_proves_cancel_recover_and_terminal_paths() {
    let mut session = SpeechEngineSession::new(SpeechClientSurface::DesktopHarness, None);

    session.ingest_fake_audio(pcm_buffer(1), Some("cancel this"));
    session.finalize_user_turn("cancel this");
    session.cancel();
    session.recover();
    session.finish();

    assert_eq!(session.current_turn_state(), SpeechTurnState::Terminal);
    assert_eq!(session.output_flush_count(), 1);
    assert!(session
        .transitions()
        .iter()
        .any(|transition| transition.to == SpeechTurnState::Cancelled));
    assert!(session
        .transitions()
        .iter()
        .any(|transition| transition.to == SpeechTurnState::Recovering));
}
