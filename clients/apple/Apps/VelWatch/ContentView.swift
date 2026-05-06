import AVFoundation
#if canImport(Speech)
import Speech
#endif
#if canImport(WatchKit)
import WatchKit
#endif
import SwiftUI
import VelAPI
import VelApplePlatform
import VelApplication

struct ContentView: View {
    let appEnvironment: VelAppEnvironment
    @EnvironmentObject var store: VelWatchStore
    @StateObject private var voiceModel = WatchVoiceCaptureModel()
    @State private var threadText = ""
    @State private var showsThreadPeek = true

    var body: some View {
        List {
            sectionVoice
            sectionActiveTask
            sectionNudges
            sectionThreadPeek
        }
        .navigationTitle("Vel")
        .listStyle(.plain)
        .task {
            await store.refresh()
            await voiceModel.ensurePermissionsKnown()
        }
        .refreshable {
            await store.refresh()
        }
    }

    @ViewBuilder
    private var sectionActiveTask: some View {
        Section("Active task") {
            VStack(alignment: .leading, spacing: 6) {
                Text(store.activeTaskTitle)
                    .font(.headline)
                    .lineLimit(3)

                if let detail = store.activeTaskDetail {
                    Label(detail, systemImage: "target")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }

                if let scheduleDetail = store.scheduleDetail {
                    Text(scheduleDetail)
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                }

                if let mode = store.mode {
                    Text("Mode: \(mode)")
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                }

                if let driftSummary = store.driftSummary {
                    Label(driftSummary, systemImage: "waveform.path.ecg")
                        .font(.caption)
                        .foregroundStyle(.orange)
                }

                if let scheduleProposalStatus = store.scheduleProposalStatus {
                    Text(scheduleProposalStatus)
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                }

                if store.pendingActionCount > 0 {
                    Label("\(store.pendingActionCount) queued", systemImage: "arrow.triangle.2.circlepath")
                        .font(.caption2)
                        .foregroundStyle(.yellow)
                }

                HStack {
                    Button("Wake") {
                        playHaptic(.success)
                        Task { await store.emitDayBoundary(kind: "wake", sourceAPI: "watch_manual_wake") }
                    }
                    Button("Bed") {
                        playHaptic(.directionDown)
                        Task { await store.emitDayBoundary(kind: "bedtime_intent", sourceAPI: "watch_manual_bedtime") }
                    }
                }
                .buttonStyle(.bordered)

                Text(store.transportSummary)
                    .font(.caption2)
                    .foregroundStyle(.secondary)
            }
        }
    }

    @ViewBuilder
    private var sectionNudges: some View {
        Section("Nudges") {
            if store.nudgeCount == 0 {
                Text("No active nudges")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            } else {
                VStack(alignment: .leading, spacing: 8) {
                    Text(store.message)
                        .font(.caption)
                        .lineLimit(3)
                    HStack {
                        Button("Done") {
                            playHaptic(.success)
                            Task { await store.markTopNudgeDone() }
                        }
                        Button("Snooze 10m") {
                            playHaptic(.directionDown)
                            Task { await store.snoozeTopNudge(minutes: 10) }
                        }
                    }
                    .buttonStyle(.bordered)
                }
            }
        }
    }

    @ViewBuilder
    private var sectionThreadPeek: some View {
        Section("Thread") {
            Button {
                showsThreadPeek.toggle()
            } label: {
                HStack {
                    VStack(alignment: .leading, spacing: 3) {
                        Text(store.threadPreviewTitle)
                            .font(.caption)
                            .lineLimit(1)
                        if let threadID = store.activeThreadID {
                            Text(threadID)
                                .font(.caption2)
                                .foregroundStyle(.secondary)
                                .lineLimit(1)
                        }
                    }
                    Spacer()
                    Image(systemName: showsThreadPeek ? "chevron.up" : "chevron.down")
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                }
            }
            .buttonStyle(.plain)

            if showsThreadPeek {
                Text(store.threadPreviewSummary)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                    .lineLimit(4)

                TextField("Append", text: $threadText)
                    .textInputAutocapitalization(.sentences)
                    .submitLabel(.send)
                    .onSubmit {
                        submitThreadText()
                    }

                HStack {
                    Button("Append") {
                        submitThreadText()
                    }
                    .buttonStyle(.borderedProminent)
                    .disabled(threadText.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)

                    Button("Handoff") {
                        submitEscalation()
                    }
                    .buttonStyle(.bordered)
                    .disabled(threadText.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                }

                statusFootnote(store.lastActionStatus)
            }
        }
    }

    @ViewBuilder
    private var sectionThreadAppend: some View {
        Section("Follow through") {
            if let threadID = store.activeThreadID {
                Text("Current thread: \(threadID)")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
                    .lineLimit(1)
            } else {
                Text("No active thread found. Input is saved as a note.")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
            }

            TextField("Type note", text: $threadText)
                .textInputAutocapitalization(.sentences)
                .submitLabel(.send)
                .onSubmit {
                    submitThreadText()
                }

            Button("Append") {
                submitThreadText()
            }
            .buttonStyle(.borderedProminent)
            .disabled(threadText.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)

            Button("Escalate to phone") {
                submitEscalation()
            }
            .buttonStyle(.bordered)
            .disabled(threadText.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)

            Text(store.handoffSummary)
                .font(.caption2)
                .foregroundStyle(.secondary)

            statusFootnote(store.lastActionStatus)
        }
    }

    @ViewBuilder
    private var sectionVoice: some View {
        Section {
            VStack(spacing: 10) {
                Button {
                    playHaptic(voiceModel.isRecording ? .stop : .start)
                    Task { await voiceModel.toggleRecording(using: store) }
                } label: {
                    VStack(spacing: 8) {
                        ZStack {
                            Circle()
                                .fill(voiceModel.isRecording ? Color.red.opacity(0.22) : Color.orange.opacity(0.18))
                                .frame(width: 76, height: 76)
                            Circle()
                                .stroke(voiceModel.isRecording ? Color.red.opacity(0.85) : Color.orange.opacity(0.90), lineWidth: 3)
                                .frame(width: 66, height: 66)
                            Image(systemName: voiceModel.isRecording ? "stop.fill" : "mic.fill")
                                .font(.system(size: 28, weight: .semibold))
                                .foregroundStyle(voiceModel.isRecording ? Color.red : Color.orange)
                        }

                        Text(voiceModel.isRecording ? "Listening" : voiceModel.primaryVoiceLabel)
                            .font(.headline)
                            .foregroundStyle(.primary)

                        Text(voiceModel.isRecording ? "Tap to stop" : voiceModel.secondaryVoiceLabel)
                            .font(.caption2)
                            .foregroundStyle(.secondary)
                    }
                }
                .buttonStyle(.plain)
                .frame(maxWidth: .infinity)

                if voiceModel.isRecording {
                    ProgressView()
                        .controlSize(.small)
                        .tint(Color.orange)
                }
            }
            .padding(.vertical, 8)
            .listRowBackground(
                RoundedRectangle(cornerRadius: 14, style: .continuous)
                    .fill(Color.orange.opacity(0.11))
                    .overlay(
                        RoundedRectangle(cornerRadius: 14, style: .continuous)
                            .stroke(Color.orange.opacity(0.24), lineWidth: 1)
                    )
            )

            HStack {
                PermissionChip(label: "Mic", state: voiceModel.microphonePermission)
                PermissionChip(label: "Speech", state: voiceModel.speechPermission)
            }

            if voiceModel.speechPermission != .granted || voiceModel.microphonePermission != .granted {
                Button("Request permissions") {
                    Task {
                        await voiceModel.requestPermissions()
                    }
                }
                .buttonStyle(.bordered)
            }

            if voiceModel.isRecording {
                Text("Listening...")
                    .font(.caption)
                    .foregroundStyle(.orange)
            }

            if !voiceModel.transcript.isEmpty {
                Text(voiceModel.transcript)
                    .font(.caption)
                    .foregroundStyle(.secondary)

                Button("Append transcript") {
                    playHaptic(.click)
                    submitThreadText(from: voiceModel.transcript)
                    voiceModel.clearTranscript()
                }
                .buttonStyle(.bordered)

                Button("Save as note") {
                    playHaptic(.click)
                    submitVoiceCapture()
                }
                .buttonStyle(.bordered)
            }

            if let error = voiceModel.errorMessage {
                statusFootnote(error)
            }

            statusFootnote(store.lastActionStatus)
        }
    }

    @ViewBuilder
    private func statusFootnote(_ value: String?) -> some View {
        if let value, !value.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            Text(value)
                .font(.caption2)
                .foregroundStyle(.secondary)
        }
    }

    private func submitThreadText() {
        submitThreadText(from: threadText)
        Task {
            await MainActor.run { threadText = "" }
        }
    }

    private func submitThreadText(from value: String) {
        let trimmed = value.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }

        Task {
            await store.submitThreadText(trimmed)
        }
    }

    private func submitVoiceCapture() {
        let trimmed = voiceModel.transcript.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }
        Task {
            await store.createCapture(text: trimmed, type: "watch_voice_note", source: "apple_watch_voice")
            await MainActor.run {
                voiceModel.clearTranscript()
            }
        }
    }

    private func submitEscalation() {
        let trimmed = threadText.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }
        playHaptic(.notification)
        Task {
            await store.queueEscalationRequest(trimmed)
            await MainActor.run { threadText = "" }
        }
    }

    private func playHaptic(_ type: WKHapticType) {
        #if canImport(WatchKit)
        WKInterfaceDevice.current().play(type)
        #endif
    }
}

private enum WatchPermissionState: String, Codable {
    case unknown
    case granted
    case denied

    var displayLabel: String {
        switch self {
        case .unknown:
            return "Unknown"
        case .granted:
            return "Granted"
        case .denied:
            return "Denied"
        }
    }

    var icon: String {
        switch self {
        case .unknown:
            return "questionmark.circle"
        case .granted:
            return "checkmark.circle"
        case .denied:
            return "xmark.circle"
        }
    }

    var color: Color {
        switch self {
        case .unknown:
            return .secondary
        case .granted:
            return .green
        case .denied:
            return .red
        }
    }
}

private struct PermissionRow: View {
    let label: String
    let state: WatchPermissionState

    var body: some View {
        HStack {
            Text(label)
            Spacer()
            Label(state.displayLabel, systemImage: state.icon)
                .foregroundStyle(state.color)
                .font(.caption2)
        }
    }
}

private struct PermissionChip: View {
    let label: String
    let state: WatchPermissionState

    var body: some View {
        Label(label, systemImage: state.icon)
            .font(.caption2)
            .foregroundStyle(state.color)
            .lineLimit(1)
            .padding(.horizontal, 8)
            .padding(.vertical, 4)
            .background(state.color.opacity(0.14), in: Capsule())
    }
}

@MainActor
private final class WatchVoiceCaptureModel: NSObject, ObservableObject {
    @Published var speechPermission: WatchPermissionState = .unknown
    @Published var microphonePermission: WatchPermissionState = .unknown
    @Published var isRecording = false
    @Published var transcript = ""
    @Published var errorMessage: String?
    @Published private(set) var latestDuplexState: SpeechTurnStateData = .idle

    var supportsLocalSpeechCapture: Bool {
#if canImport(Speech)
        return true
#else
        return false
#endif
    }

    var primaryVoiceLabel: String {
        supportsLocalSpeechCapture ? "Voice capture" : "Phone voice handoff"
    }

    var secondaryVoiceLabel: String {
        supportsLocalSpeechCapture ? "Tap to talk" : "Continue on iPhone"
    }

#if canImport(Speech)
    private let speechRecognizer = SFSpeechRecognizer(locale: Locale(identifier: "en_US"))
    private var recognitionRequest: SFSpeechAudioBufferRecognitionRequest?
    private var recognitionTask: SFSpeechRecognitionTask?
#endif
    private let audioEngine = AVAudioEngine()
    private var duplexEvents: [SpeechClientEventData] = []
    private var duplexConversationID: String?
    private var duplexAudioSequenceID = 0
    private var lastDuplexPartialTranscript = ""
    private var lastDuplexFinalTranscript = ""

    func ensurePermissionsKnown() async {
#if canImport(Speech)
        speechPermission = Self.mapSpeechPermission(SFSpeechRecognizer.authorizationStatus())
#else
        speechPermission = .denied
#endif
        microphonePermission = Self.mapMicrophonePermission(AVAudioSession.sharedInstance().recordPermission)
    }

    func requestPermissions() async {
#if canImport(Speech)
        let speechStatus = await withCheckedContinuation { continuation in
            SFSpeechRecognizer.requestAuthorization { status in
                continuation.resume(returning: status)
            }
        }
#else
        let speechStatus = WatchPermissionState.denied
#endif
        let micGranted = await withCheckedContinuation { continuation in
            AVAudioSession.sharedInstance().requestRecordPermission { granted in
                continuation.resume(returning: granted)
            }
        }

#if canImport(Speech)
        speechPermission = Self.mapSpeechPermission(speechStatus)
#else
        speechPermission = speechStatus
#endif
        microphonePermission = micGranted ? .granted : .denied
    }

    func toggleRecording(using store: VelWatchStore) async {
        if isRecording {
            stopRecording(save: true)
            await submitDuplexEventsIfReachable(using: store)
        } else {
            await startRecording(using: store)
        }
    }

    func clearTranscript() {
        transcript = ""
        errorMessage = nil
    }

    private func startRecording(using store: VelWatchStore) async {
        errorMessage = nil
        transcript = ""
        resetDuplexEvents()

#if !canImport(Speech)
        speechPermission = .denied
        await requestPhoneVoiceHandoff(using: store, reason: "watch_local_speech_unavailable")
        return
#else
        if speechPermission == .unknown || microphonePermission == .unknown {
            await requestPermissions()
        }

        guard speechPermission == .granted else {
            errorMessage = "Speech recognition permission required."
            return
        }
        guard microphonePermission == .granted else {
            errorMessage = "Microphone permission required."
            return
        }
        guard let speechRecognizer, speechRecognizer.isAvailable else {
            errorMessage = "Speech recognizer is unavailable."
            return
        }

        stopRecording(save: false)

        do {
            let session = AVAudioSession.sharedInstance()
            try session.setCategory(.record, mode: .default, options: [.duckOthers])
            try session.setActive(true, options: .notifyOthersOnDeactivation)

            let request = SFSpeechAudioBufferRecognitionRequest()
            request.shouldReportPartialResults = true
            recognitionRequest = request

            let inputNode = audioEngine.inputNode
            inputNode.removeTap(onBus: 0)
            let format = inputNode.outputFormat(forBus: 0)
            inputNode.installTap(onBus: 0, bufferSize: 1024, format: format) { [weak self] buffer, _ in
                self?.recognitionRequest?.append(buffer)
            }

            audioEngine.prepare()
            try audioEngine.start()
            isRecording = true
            appendDuplexEvent(.startListening(surface: .watchProxy, conversationID: currentDuplexConversationID()))
            appendDuplexAudioInput(format: format)
            await submitDuplexEventsIfReachable(using: store)

            recognitionTask = speechRecognizer.recognitionTask(with: request) { [weak self] result, error in
                guard let self else { return }
                Task { @MainActor in
                    if let result {
                        let text = result.bestTranscription.formattedString
                        self.transcript = text
                        if result.isFinal {
                            self.appendDuplexFinalTranscript(text)
                            self.stopRecording(save: true)
                            await self.submitDuplexEventsIfReachable(using: store)
                        } else {
                            self.appendDuplexPartialTranscript(text)
                            await self.submitDuplexEventsIfReachable(using: store)
                        }
                    }

                    if let error {
                        self.errorMessage = error.localizedDescription
                        self.stopRecording(save: !self.transcript.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                    }
                }
            }
        } catch {
            errorMessage = "Failed to start voice capture. \(error.localizedDescription)"
            stopRecording(save: false)
        }
#endif
    }

    private func requestPhoneVoiceHandoff(using store: VelWatchStore, reason: String) async {
        appendDuplexEvent(.startListening(surface: .watchProxy, conversationID: currentDuplexConversationID()))
        await submitDuplexEventsIfReachable(using: store)
        await store.queueVoiceHandoffRequest(reason: reason)
        errorMessage = "Watch-local speech is unavailable in this build. Continue voice on iPhone."
    }

    private func stopRecording(save: Bool) {
        if audioEngine.isRunning {
            audioEngine.stop()
            audioEngine.inputNode.removeTap(onBus: 0)
        }

#if canImport(Speech)
        recognitionRequest?.endAudio()
        recognitionRequest = nil
        recognitionTask?.cancel()
        recognitionTask = nil
#endif
        isRecording = false

        try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)

        if !save {
            transcript = ""
        }
    }

    private func resetDuplexEvents() {
        latestDuplexState = .idle
        duplexEvents = []
        duplexConversationID = "conv_watch_voice_\(UUID().uuidString.replacingOccurrences(of: "-", with: "").lowercased())"
        duplexAudioSequenceID = 0
        lastDuplexPartialTranscript = ""
        lastDuplexFinalTranscript = ""
    }

    private func currentDuplexConversationID() -> String {
        if let duplexConversationID {
            return duplexConversationID
        }
        let id = "conv_watch_voice_\(UUID().uuidString.replacingOccurrences(of: "-", with: "").lowercased())"
        duplexConversationID = id
        return id
    }

    private func appendDuplexEvent(_ event: SpeechClientEventData) {
        duplexEvents.append(event)
    }

    private func appendDuplexPartialTranscript(_ text: String) {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty, trimmed != lastDuplexPartialTranscript else { return }
        lastDuplexPartialTranscript = trimmed
        appendDuplexEvent(.partialTranscript(trimmed))
    }

    private func appendDuplexFinalTranscript(_ text: String) {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty, trimmed != lastDuplexFinalTranscript else { return }
        lastDuplexFinalTranscript = trimmed
        lastDuplexPartialTranscript = ""
        appendDuplexEvent(.finalTranscript(trimmed))
    }

    private func appendDuplexAudioInput(format: AVAudioFormat) {
        duplexAudioSequenceID += 1
        appendDuplexEvent(
            .audioInput(
                buffer: SpeechAudioBufferDescriptorData(
                    sequenceID: duplexAudioSequenceID,
                    frameCount: 1024,
                    format: SpeechAudioFormatData(
                        sampleRateHz: Int(format.sampleRate.rounded()),
                        channels: Int(format.channelCount),
                        sampleFormat: .f32
                    )
                )
            )
        )
    }

    private func submitDuplexEventsIfReachable(using store: VelWatchStore) async {
        guard !duplexEvents.isEmpty else { return }
        do {
            let response = try await store.client.appleDuplexVoiceEvents(
                AppleDuplexVoiceEventsRequestData(events: duplexEvents)
            )
            latestDuplexState = response.state.turn_state
        } catch {
            // Watch voice capture remains an edge transcript source while the duplex bridge is proved.
        }
    }

    #if canImport(Speech)
    private static func mapSpeechPermission(_ value: SFSpeechRecognizerAuthorizationStatus) -> WatchPermissionState {
        switch value {
        case .authorized:
            return .granted
        case .denied, .restricted:
            return .denied
        case .notDetermined:
            return .unknown
        @unknown default:
            return .unknown
        }
    }
    #endif

    private static func mapMicrophonePermission(_ value: AVAudioSession.RecordPermission) -> WatchPermissionState {
        switch value {
        case .granted:
            return .granted
        case .denied:
            return .denied
        case .undetermined:
            return .unknown
        @unknown default:
            return .unknown
        }
    }
}
