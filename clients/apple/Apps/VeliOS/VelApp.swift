import SwiftUI
import VelApplePlatform
import VelApplication
import VelAPI
import VelEmbeddedBridge
#if canImport(UIKit)
import UIKit
#endif

@main
struct VelApp: App {
    @StateObject private var client: VelClientStore
    private let appEnvironment: VelAppEnvironment

    init() {
        let environment = VelAppEnvironment.bootstrap(
            capabilities: FeatureCapabilityMapper.currentIOSDevice()
        )
        self.appEnvironment = environment
        _client = StateObject(
            wrappedValue: VelClientStore(embeddedBridge: environment.embeddedBridge)
        )

#if canImport(UIKit)
        if #available(iOS 15.0, *) {
            UITableView.appearance().sectionHeaderTopPadding = 0
        }
#endif
    }

    var body: some Scene {
        WindowGroup {
            ContentView(appEnvironment: appEnvironment)
                .environmentObject(client)
                .tint(.orange)
                .onOpenURL { url in
                    Task { await client.handlePairingURL(url) }
                }
        }
    }
}

@MainActor
final class VelClientStore: ObservableObject {
    let client: VelClient
    let offlineStore = VelOfflineStore()
    private let embeddedBridge: any EmbeddedBridgeSurface
    private let companionTrustStore: VelCompanionTrustStore

    @Published var isReachable = false
    @Published var isSyncing = false
    @Published var errorMessage: String?
    @Published var activeBaseURL: String?
    @Published var activeTransport: String?
    @Published var authorityLabel: String?
    @Published var routeAttemptSummary: String?
    @Published var pendingActionCount = 0
    @Published var lastSyncAt: Date?
    @Published var clusterBootstrap: ClusterBootstrapData?
    @Published var clusterWorkers: ClusterWorkersData?
    @Published var clusterWorkersStatusMessage: String?
    @Published var fallbackDiscoveredWorkers: [WorkerPresenceData] = []
    @Published var linkedNodes: [LinkedNodeData] = []
    @Published var phoneCompanionIdentity: PhoneCompanionIdentityData?
    @Published var trustedAuthority: TrustedAuthorityStateData?
    @Published var companionPairingFeedback: String?

    @Published var context: CurrentContextData?
    @Published var now: NowData?
    @Published var nudges: [NudgeData] = []
    @Published var commitments: [CommitmentData] = []
    @Published var projects: [ProjectRecordData] = []
    @Published var actionItems: [ActionItemData] = []
    @Published private(set) var actionInboxOrigin: InboxDataOrigin = .unavailable
    @Published var signals: [SignalData] = []
    @Published var morningDailyLoop: DailyLoopSessionData?
    @Published var standupDailyLoop: DailyLoopSessionData?
    @Published var planningProfile: PlanningProfileResponseData?
    @Published var operatorSettings: AppleSettingsData?
    @Published var operatorIntegrations: AppleIntegrationsData?
    @Published var integrationConnections: [AppleIntegrationConnectionData] = []

    var configuredBaseURLHint: String? {
        let defaults = UserDefaults.standard
        let keys = [
            "vel_lan_base_url",
            "lan_base_url",
            "vel_base_url",
            "base_url",
            "vel_tailscale_url",
            "tailscale_base_url",
        ]
        for key in keys {
            if let value = defaults.string(forKey: key)?.trimmingCharacters(in: .whitespacesAndNewlines),
               value.isEmpty == false {
                return value
            }
        }
        return nil
    }

    var routeBaseURLHint: String? {
        if let configuredBaseURLHint {
            return "Configured route: \(configuredBaseURLHint)"
        }
        if let trusted = Self.baseURLSummary(
            label: "Trusted routes",
            urls: trustedAuthorityBaseURLs()
        ) {
            return trusted
        }
        return Self.baseURLSummary(
            label: "Discovered routes",
            urls: VelEndpointResolver.discoveredBaseURLs()
        )
    }

    var effectiveAuthorityLabel: String? {
        Self.firstNonEmpty([
            authorityLabel,
            now?.mesh_summary?.authority_label,
            trustedAuthority?.authority_display_name,
        ])
    }

    private var routeAttemptFailures: [String] = []

    init(
        embeddedBridge: any EmbeddedBridgeSurface = NoopEmbeddedBridgeSurface(),
        companionTrustStore: VelCompanionTrustStore = VelCompanionTrustStore()
    ) {
        self.embeddedBridge = embeddedBridge
        self.companionTrustStore = companionTrustStore
        let initial = VelEndpointResolver.candidateBaseURLs().first
            ?? URL(string: "http://127.0.0.1:4130")!
        client = VelClient(baseURL: initial)
        applyCachedState()
        loadCompanionTrustState()
    }

    func refresh() async {
        isSyncing = true
        defer { isSyncing = false }

        client.configuration = .shared()
        routeAttemptFailures = []
        routeAttemptSummary = nil
        var attemptedCandidates: [URL] = []
        let trustedCandidates = trustedAuthorityBaseURLs()
        let configuredCandidates = VelEndpointResolver.candidateBaseURLs()
        let initialCandidates = Self.uniqueBaseURLs([trustedCandidates, configuredCandidates])
        if trustedCandidates.isEmpty {
            print("Vel refresh: using configured/discovered routes: \(initialCandidates.map(\.absoluteString).joined(separator: ", "))")
        } else {
            print("Vel refresh: using trusted routes first, then configured/discovered routes: \(initialCandidates.map(\.absoluteString).joined(separator: ", "))")
        }

        if let lastError = await refresh(using: initialCandidates, attemptedCandidates: &attemptedCandidates) {
            VelEndpointResolver.removeDiscoveredBaseURLs(attemptedCandidates)
            let discoveredCandidates = await VelEndpointResolver.discoverLANBaseURLs()
                .filter { candidate in
                    !attemptedCandidates.contains(candidate)
                }
            if discoveredCandidates.isEmpty == false {
                if let discoveredError = await refresh(using: discoveredCandidates, attemptedCandidates: &attemptedCandidates) {
                    applyOfflineFallback(lastError: discoveredError)
                }
                return
            }
            applyOfflineFallback(lastError: lastError)
            return
        }
    }

    private func trustedAuthorityBaseURLs() -> [URL] {
        guard let trustedAuthority else { return [] }
        return Self.trustedAuthorityBaseURLs(from: trustedAuthority.bootstrap_artifact)
    }

    private static func trustedAuthorityBaseURLs(from artifact: TrustBootstrapArtifactData) -> [URL] {
        let urls = artifact.endpoints.compactMap { URL(string: $0.base_url) }
        return VelEndpointResolver.phonePairingBaseURLs(urls)
    }

    private static func uniqueBaseURLs(_ groups: [[URL]]) -> [URL] {
        groups.flatMap { $0 }.reduce(into: [URL]()) { partial, url in
            if !partial.contains(url) {
                partial.append(url)
            }
        }
    }

    private func refresh(
        using candidates: [URL],
        attemptedCandidates: inout [URL]
    ) async -> Error? {
        guard !candidates.isEmpty else {
            return VelClientError.apiError("No Vel route is configured yet.")
        }

        var lastError: Error?

        for candidate in candidates {
            attemptedCandidates.append(candidate)
            client.baseURL = candidate
            do {
                _ = try await client.health(timeoutInterval: 3.0)
                print("Vel refresh: health ok for \(candidate.absoluteString)")

                let (bootstrap, companionAccessUsed) = try await loadSyncBootstrapForActiveCandidate()
                print("Vel refresh: bootstrap loaded from \(companionAccessUsed ? "companion" : "operator") route \(candidate.absoluteString)")
                if !companionAccessUsed {
                    _ = await offlineStore.drainQueuedActions(using: client)
                }
                let workersResult = await loadClusterWorkers(
                    activeCandidate: candidate,
                    localBootstrap: bootstrap.cluster,
                    companionAccessUsed: companionAccessUsed
                )
                let workers = workersResult.workers
                let linkedNodes = companionAccessUsed
                    ? bootstrap.linked_nodes
                    : ((try? await client.linkingStatus()) ?? bootstrap.linked_nodes)
                let planningProfile = try? await client.planningProfile()
                let operatorSettings = try? await listOperatorSettings()
                let operatorIntegrations = try? await listOperatorIntegrations()
                let integrationConnections = (try? await listIntegrationConnections(includeDisabled: true)) ?? []
                let morningDailyLoop = try? await client.activeDailyLoopSession(
                    sessionDate: currentDailyLoopSessionDate(),
                    phase: .morningOverview
                )
                let standupDailyLoop = try? await client.activeDailyLoopSession(
                    sessionDate: currentDailyLoopSessionDate(),
                    phase: .standup
                )
                let now = await loadNowForActiveCandidate(
                    companionAccessUsed: companionAccessUsed,
                    bootstrap: bootstrap
                )
                offlineStore.hydrate(from: bootstrap)
                if let now {
                    offlineStore.saveCachedNow(now)
                }
                offlineStore.saveCachedLinkedNodes(linkedNodes)
                persistDiscoveryRoutes(
                    activeCandidate: candidate,
                    bootstrap: bootstrap.cluster,
                    workers: workers?.workers ?? workersResult.fallbackWorkers,
                    linkedNodes: linkedNodes
                )
                if let morningDailyLoop {
                    offlineStore.saveCachedDailyLoopSession(morningDailyLoop)
                } else {
                    offlineStore.clearCachedDailyLoopSession(phase: .morningOverview)
                }
                if let standupDailyLoop {
                    offlineStore.saveCachedDailyLoopSession(standupDailyLoop)
                } else {
                    offlineStore.clearCachedDailyLoopSession(phase: .standup)
                }

                let recentSignals = companionAccessUsed
                    ? ((try? await client.signals(limit: 80)) ?? offlineStore.cachedSignals())
                    : (try await client.signals(limit: 80))
                offlineStore.saveCachedSignals(recentSignals)

                isReachable = true
                errorMessage = nil
                routeAttemptFailures = []
                routeAttemptSummary = nil
                activeBaseURL = candidate.absoluteString
                activeTransport = bootstrap.cluster.sync_transport
                authorityLabel = bootstrap.cluster.node_display_name
                lastSyncAt = Date()
                clusterBootstrap = bootstrap.cluster
                clusterWorkers = workers
                clusterWorkersStatusMessage = workersResult.message
                fallbackDiscoveredWorkers = workersResult.fallbackWorkers

                context = bootstrap.current_context ?? offlineStore.cachedContext()
                self.now = now ?? offlineStore.cachedNow()
                nudges = offlineStore.cachedNudgesApplyingPendingActions()
                commitments = offlineStore.cachedCommitmentsApplyingPendingActions()
                projects = offlineStore.cachedProjects()
                actionItems = bootstrap.action_items
                actionInboxOrigin = .current
                self.linkedNodes = linkedNodes
                self.planningProfile = planningProfile
                self.operatorSettings = operatorSettings
                self.operatorIntegrations = operatorIntegrations
                self.integrationConnections = integrationConnections
                signals = recentSignals
                self.morningDailyLoop = morningDailyLoop
                self.standupDailyLoop = standupDailyLoop
                pendingActionCount = offlineStore.pendingActionCount()
                return nil
            } catch {
                lastError = error
                let failure = Self.routeAttemptFailureDescription(candidate: candidate, error: error)
                routeAttemptFailures.append(failure)
                routeAttemptSummary = Self.routeAttemptSummary(routeAttemptFailures)
                print("Vel refresh: \(failure)")
                continue
            }
        }

        return lastError
    }

    private func loadSyncBootstrapForActiveCandidate() async throws -> (SyncBootstrapData, Bool) {
        if let companionAccess = try companionBootstrapAccess() {
            do {
                let bootstrap = try await client.companionSyncBootstrap(
                    nodeID: companionAccess.nodeID,
                    accessToken: companionAccess.accessToken,
                    timeoutInterval: 12.0
                )
                return (bootstrap, true)
            } catch {
                print("Vel refresh: companion bootstrap failed for paired phone: \(error.localizedDescription)")
            }
        }

        return (try await client.syncBootstrap(timeoutInterval: 12.0), false)
    }

    private func companionBootstrapAccess() throws -> (nodeID: String, accessToken: String)? {
        guard let identity = phoneCompanionIdentity,
              let trustedAuthority,
              trustedAuthority.granted_scopes.read_context
        else {
            return nil
        }
        guard let accessToken = trustedAuthority.companion_access_token?.trimmingCharacters(in: .whitespacesAndNewlines),
              !accessToken.isEmpty else {
            throw VelClientError.apiError(
                "This phone was paired before companion access tokens were issued. Re-scan a fresh desktop pairing QR to upgrade the link."
            )
        }
        return (identity.node_id, accessToken)
    }

    private func loadNowForActiveCandidate(
        companionAccessUsed: Bool,
        bootstrap: SyncBootstrapData
    ) async -> NowData? {
        if companionAccessUsed {
            return bootstrap.now
        }
        return (try? await client.now()) ?? bootstrap.now
    }

    private func persistDiscoveryRoutes(
        activeCandidate: URL,
        bootstrap: ClusterBootstrapData,
        workers: [WorkerPresenceData],
        linkedNodes: [LinkedNodeData]
    ) {
        var discoveredURLs: [URL] = [activeCandidate]

        func append(_ value: String?) {
            guard let value, let url = URL(string: value), !discoveredURLs.contains(url) else { return }
            discoveredURLs.append(url)
        }

        append(bootstrap.sync_base_url)
        append(bootstrap.tailscale_base_url)
        append(bootstrap.lan_base_url)
        append(bootstrap.configured_base_url)

        for worker in workers {
            append(worker.sync_base_url)
            append(worker.tailscale_base_url)
            append(worker.lan_base_url)
            append(worker.localhost_base_url)
        }

        for node in linkedNodes {
            append(node.sync_base_url)
            append(node.tailscale_base_url)
            append(node.lan_base_url)
            append(node.localhost_base_url)
            append(node.public_base_url)
        }

        VelEndpointResolver.replaceDiscoveredBaseURLs(discoveredURLs)
    }

    private func applyOfflineFallback(lastError: Error?) {
        isReachable = false
        activeBaseURL = nil
        activeTransport = nil
        authorityLabel = nil
        clusterBootstrap = nil
        clusterWorkers = nil
        clusterWorkersStatusMessage = nil
        fallbackDiscoveredWorkers = []
        planningProfile = nil
        operatorSettings = nil
        operatorIntegrations = nil
        integrationConnections = []
        applyCachedState()
        routeAttemptSummary = Self.routeAttemptSummary(routeAttemptFailures)

        if let lastError {
            errorMessage = appShellFeedback(
                scenario: "offline_cache_in_use",
                detail: lastError.localizedDescription
            ) ?? "Offline cache in use. \(lastError.localizedDescription)"
        } else {
            errorMessage = appShellFeedback(
                scenario: "no_reachable_endpoint"
            ) ?? "No reachable Vel endpoint. Configure vel_tailscale_url or vel_base_url."
        }
    }

    private static func baseURLSummary(label: String, urls: [URL]) -> String? {
        guard let first = urls.first else { return nil }
        if urls.count == 1 {
            return "\(label): \(first.absoluteString)"
        }
        return "\(label): \(first.absoluteString) (+\(urls.count - 1) more)"
    }

    private static func routeAttemptFailureDescription(candidate: URL, error: Error) -> String {
        "\(candidate.absoluteString): \(error.localizedDescription)"
    }

    private static func routeAttemptSummary(_ failures: [String]) -> String? {
        guard !failures.isEmpty else { return nil }
        let visibleFailures = failures.suffix(4)
        let omittedCount = failures.count - visibleFailures.count
        let suffix = omittedCount > 0 ? "\n+\(omittedCount) earlier route failure\(omittedCount == 1 ? "" : "s")" : ""
        return "Route failures:\n\(visibleFailures.joined(separator: "\n"))\(suffix)"
    }

    private static func firstNonEmpty(_ values: [String?]) -> String? {
        for value in values {
            let trimmed = value?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
            if !trimmed.isEmpty {
                return trimmed
            }
        }
        return nil
    }

    func refreshSignals() async {
        guard isReachable else {
            signals = offlineStore.cachedSignals()
            return
        }

        do {
            let recentSignals = try await client.signals(limit: 80)
            offlineStore.saveCachedSignals(recentSignals)
            signals = recentSignals
            lastSyncAt = Date()
            errorMessage = nil
        } catch {
            signals = offlineStore.cachedSignals()
            errorMessage = appShellFeedback(
                scenario: "refresh_signals_failed",
                detail: error.localizedDescription
            ) ?? "Could not refresh activity feed. \(error.localizedDescription)"
        }
    }

    func refreshNowSurfaceSources() async {
        await refresh()
        guard isReachable else { return }

        let integrations = operatorIntegrations
        let syncSources = nowSurfaceSyncSources(from: integrations)
        var failedSources: [String] = []

        for source in syncSources {
            do {
                _ = try await syncIntegrationSource(source)
            } catch {
                failedSources.append(source)
            }
        }

        await refresh()

        if failedSources.isEmpty {
            errorMessage = nil
        } else {
            errorMessage = "Could not refresh \(failedSources.joined(separator: ", ")). Other Now data was updated."
        }
    }

    private func nowSurfaceSyncSources(from integrations: AppleIntegrationsData?) -> [String] {
        guard let integrations else {
            return []
        }

        var sources: [String] = []
        if integrations.google_calendar.configured || integrations.google_calendar.connected {
            sources.append("calendar")
        }
        if integrations.todoist.configured || integrations.todoist.connected {
            sources.append("todoist")
        }

        let localSources: [(String, AppleLocalIntegrationData)] = [
            ("activity", integrations.activity),
            ("health", integrations.health),
            ("git", integrations.git),
            ("messaging", integrations.messaging),
            ("reminders", integrations.reminders),
            ("notes", integrations.notes),
            ("transcripts", integrations.transcripts),
        ]
        sources.append(contentsOf: localSources.compactMap { source, data in
            data.configured ? source : nil
        })

        return sources
    }

    func markNudgeDone(id: String) async {
        await performAction(
            queuedMessage: appShellFeedback(scenario: "queued_nudge_done") ?? "Queued nudge completion for sync.",
            remote: {
                _ = try await client.nudgeDone(id: id)
            },
            queueFallback: {
                enqueuePreparedQueuedAction(kind: "nudge.done", targetID: id, text: nil, minutes: nil)
            }
        )
    }

    func snoozeNudge(id: String, minutes: Int = 10) async {
        await performAction(
            queuedMessage: appShellFeedback(scenario: "queued_nudge_snooze") ?? "Queued nudge snooze for sync.",
            remote: {
                _ = try await client.nudgeSnooze(id: id, minutes: minutes)
            },
            queueFallback: {
                enqueuePreparedQueuedAction(kind: "nudge.snooze", targetID: id, text: nil, minutes: minutes)
            }
        )
    }

    func markCommitmentDone(id: String) async {
        await performAction(
            queuedMessage: appShellFeedback(scenario: "queued_commitment_done") ?? "Queued commitment completion for sync.",
            remote: {
                _ = try await client.markCommitmentDone(id: id)
            },
            queueFallback: {
                enqueuePreparedQueuedAction(kind: "commitment.done", targetID: id, text: nil, minutes: nil)
            }
        )
    }

    @discardableResult
    func updateNowTaskLane(
        commitmentID: String,
        lane: String,
        position: Int? = nil
    ) async -> Bool {
        guard isReachable else {
            errorMessage = "Reconnect to Vel to update the Now task lane."
            return false
        }

        do {
            let updatedNow = try await client.updateNowTaskLane(
                commitmentID: commitmentID,
                lane: lane,
                position: position
            )
            offlineStore.saveCachedNow(updatedNow)
            now = updatedNow
            pendingActionCount = offlineStore.pendingActionCount()
            errorMessage = nil
            return true
        } catch {
            errorMessage = appShellFeedback(
                scenario: "now_task_lane_update_failed",
                detail: error.localizedDescription
            ) ?? "Could not update the Now task lane. \(error.localizedDescription)"
            return false
        }
    }

    func rescheduleNowTasksToToday(commitmentIDs: [String]) async {
        let ids = commitmentIDs
            .map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }
            .filter { !$0.isEmpty }
        guard !ids.isEmpty else { return }
        guard isReachable else {
            errorMessage = "Reconnect to Vel to reschedule backlog into today."
            return
        }

        do {
            let updatedNow = try await client.rescheduleNowTasksToToday(commitmentIDs: ids)
            offlineStore.saveCachedNow(updatedNow)
            now = updatedNow
            pendingActionCount = offlineStore.pendingActionCount()
            errorMessage = nil
        } catch {
            errorMessage = appShellFeedback(
                scenario: "now_reschedule_today_failed",
                detail: error.localizedDescription
            ) ?? "Could not reschedule those tasks. \(error.localizedDescription)"
        }
    }

    func updateNowTaskDue(commitmentID: String, dueAt: Date?) async {
        let id = commitmentID.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !id.isEmpty else { return }
        guard isReachable else {
            errorMessage = "Reconnect to Vel to update the task due date."
            return
        }

        do {
            let updatedNow = try await client.updateNowTaskDue(commitmentID: id, dueAt: dueAt)
            offlineStore.saveCachedNow(updatedNow)
            now = updatedNow
            pendingActionCount = offlineStore.pendingActionCount()
            errorMessage = nil
        } catch {
            errorMessage = appShellFeedback(
                scenario: "now_task_due_update_failed",
                detail: error.localizedDescription
            ) ?? "Could not update the task due date. \(error.localizedDescription)"
        }
    }

    func createCommitment(
        text: String,
        dueAt: Date? = nil,
        project: String? = nil,
        commitmentKind: String? = nil
    ) async {
        let preparedText = embeddedBridge.configuration.permits(.localQuickActionPreparation)
            ? embeddedBridge.quickActionBridge.prepareQuickCapture(text)
            : text

        await performAction(
            queuedMessage: appShellFeedback(scenario: "queued_commitment_create") ?? "Queued commitment for sync.",
            remote: {
                _ = try await client.createCommitment(
                    text: preparedText,
                    dueAt: dueAt,
                    project: project,
                    commitmentKind: commitmentKind
                )
            },
            queueFallback: {
                enqueuePreparedQueuedAction(
                    kind: "commitment.create",
                    targetID: nil,
                    text: packageOfflineRequestPayload(
                        kind: "commitment.create",
                        payload: preparedText
                    ),
                    minutes: nil
                )
            }
        )
    }

    func updateCommitmentTask(
        id: String,
        dueAt: Date?,
        project: String?,
        commitmentKind: String?
    ) async -> Bool {
        guard isReachable else {
            errorMessage = "Reconnect to Vel to edit this task."
            return false
        }

        do {
            _ = try await client.updateCommitment(
                id: id,
                dueAt: dueAt,
                project: project,
                commitmentKind: commitmentKind
            )
            await refresh()
            errorMessage = nil
            return true
        } catch {
            errorMessage = appShellFeedback(
                scenario: "commitment_edit_failed",
                detail: error.localizedDescription
            ) ?? "Could not edit task. \(error.localizedDescription)"
            return false
        }
    }

    func createCapture(
        text: String,
        type: String = "note",
        source: String = "apple"
    ) async {
        let preparedText: String
        if embeddedBridge.configuration.permits(.localQuickActionPreparation) {
            preparedText = embeddedBridge.quickActionBridge.prepareQuickCapture(text)
        } else {
            preparedText = text
        }
        let queueText = packageOfflineRequestPayload(
            kind: "capture.create",
            payload: embeddedBridge.captureMetadataBridge.prepareQueuedCaptureText(
                text: preparedText,
                type: type,
                source: source
            )
        )

        await performAction(
            queuedMessage: appShellFeedback(scenario: "queued_capture_create") ?? "Queued capture for sync.",
            remote: {
                _ = try await client.createCapture(text: preparedText, type: type, source: source)
            },
            queueFallback: {
                enqueuePreparedQueuedAction(kind: "capture.create", targetID: nil, text: queueText, minutes: nil)
            }
        )
    }

    func submitAssistantEntry(
        text: String,
        conversationID: String? = nil
    ) async -> AssistantEntryResponseData? {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return nil }
        let preparedDraft = embeddedBridge.configuration.permits(.localThreadDraftPackaging)
            ? embeddedBridge.threadDraftBridge.prepareThreadDraft(trimmed, conversationID: conversationID)
            : embeddedBridge.threadDraftBridge.prepareThreadDraft(
                embeddedBridge.quickActionBridge.prepareQuickCapture(trimmed),
                conversationID: conversationID
            )
        let preparedText = preparedDraft.payload
        let preparedConversationID = preparedDraft.requestedConversationID

        do {
            let response = try await client.submitAssistantEntry(text: preparedText, conversationID: preparedConversationID)
            pendingActionCount = offlineStore.pendingActionCount()
            await refresh()
            errorMessage = nil
            return response
        } catch {
            let fallbackText = embeddedBridge.assistantEntryFallbackBridge
                .prepareAssistantEntryFallback(
                    text: preparedText,
                    conversationID: preparedConversationID
                )
                .payload

            offlineStore.enqueueCaptureCreate(
                text: packageOfflineRequestPayload(
                    kind: "assistant_entry",
                    payload: embeddedBridge.captureMetadataBridge.prepareQueuedCaptureText(
                        text: fallbackText,
                        type: "assistant_entry",
                        source: "apple_ios_chat"
                    )
                )
            )
            pendingActionCount = offlineStore.pendingActionCount()
            errorMessage = appShellFeedback(
                scenario: "assistant_entry_queued"
            ) ?? "Assistant message queued for sync."
            await refresh()
            return nil
        }
    }

    // Context is explicitly operator-thread scoped. Never repackage it as an
    // offline capture or obtain it from a companion-only read route.
    var threadViewContextRoute: ConversationViewContextRoute? {
        ConversationViewContextRoute(
            publishedBaseURL: activeBaseURL, clientBaseURL: client.baseURL,
            isReachable: isReachable, isSyncing: isSyncing,
            isCompanion: companionReadHeaders() != nil
        )
    }

    var canSubmitThreadViewContext: Bool { threadViewContextRoute != nil }

    func currentThreadViewContext(_ draft: ConversationViewContextDraft,
                                  route: ConversationViewContextRoute) async throws -> Bool {
        guard threadViewContextRoute == route,
              let pinned = client.threadContextClient(for: route) else { return false }
        let records = try await pinned.conversations(limit: 40)
        return threadViewContextRoute == route &&
            records.contains { draft.matches(conversationID: $0.id, updatedAt: $0.updated_at) }
    }

    func submitThreadViewContext(text: String, draft: ConversationViewContextDraft,
                                 route: ConversationViewContextRoute) async throws -> AssistantEntryResponseData? {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty, threadViewContextRoute == route,
              let pinned = client.threadContextClient(for: route) else { return nil }
        // The server validates the revision again before writing the turn.
        // The pinned client cannot follow a concurrent refresh to a new host.
        return try await pinned.submitAssistantEntry(text: trimmed, conversationID: draft.conversationID, viewContext: draft)
    }

    func listConversations(archived: Bool = false, limit: Int = 40) async throws -> [AppleConversationData] {
        let archivedValue = archived ? "true" : "false"
        if let companionHeaders = companionReadHeaders() {
            return try await authorizedGet(
                "/v1/linking/companions/conversations?archived=\(archivedValue)&limit=\(limit)",
                as: [AppleConversationData].self,
                additionalHeaders: companionHeaders
            )
        }
        let path = "/api/conversations?archived=\(archivedValue)&limit=\(limit)"
        return try await authorizedGet(path, as: [AppleConversationData].self)
    }

    func listConversationMessages(
        conversationID: String,
        limit: Int = 120
    ) async throws -> [AppleMessageData] {
        let encodedID = conversationID.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? conversationID
        if let companionHeaders = companionReadHeaders() {
            return try await authorizedGet(
                "/v1/linking/companions/conversations/\(encodedID)/messages?limit=\(limit)",
                as: [AppleMessageData].self,
                additionalHeaders: companionHeaders
            )
        }
        return try await authorizedGet("/api/conversations/\(encodedID)/messages?limit=\(limit)", as: [AppleMessageData].self)
    }

    func listOperatorSettings() async throws -> AppleSettingsData {
        try await authorizedGet("/api/settings", as: AppleSettingsData.self)
    }

    func listOperatorIntegrations() async throws -> AppleIntegrationsData {
        try await authorizedGet("/api/integrations", as: AppleIntegrationsData.self)
    }

    func listIntegrationConnections(
        family: String? = nil,
        providerKey: String? = nil,
        includeDisabled: Bool = false
    ) async throws -> [AppleIntegrationConnectionData] {
        var queryItems: [String] = []
        if let family, !family.isEmpty {
            queryItems.append("family=\(family.addingPercentEncoding(withAllowedCharacters: .urlQueryAllowed) ?? family)")
        }
        if let providerKey, !providerKey.isEmpty {
            queryItems.append("provider_key=\(providerKey.addingPercentEncoding(withAllowedCharacters: .urlQueryAllowed) ?? providerKey)")
        }
        if includeDisabled {
            queryItems.append("include_disabled=true")
        }
        let suffix = queryItems.isEmpty ? "" : "?\(queryItems.joined(separator: "&"))"
        return try await authorizedGet("/api/integrations/connections\(suffix)", as: [AppleIntegrationConnectionData].self)
    }

    func startGoogleCalendarAuth() async throws -> AppleGoogleCalendarAuthStartData {
        try await authorizedPost("/api/integrations/google-calendar/auth/start", body: EmptyJSONBody())
    }

    func disconnectGoogleCalendar() async throws {
        let integrations = try await authorizedPost("/api/integrations/google-calendar/disconnect", body: EmptyJSONBody(), as: AppleIntegrationsData.self)
        operatorIntegrations = integrations
    }

    func disconnectTodoist() async throws {
        let integrations = try await authorizedPost("/api/integrations/todoist/disconnect", body: EmptyJSONBody(), as: AppleIntegrationsData.self)
        operatorIntegrations = integrations
    }

    func syncIntegrationSource(_ source: String) async throws -> SyncResultData {
        try await authorizedPost(
            "/v1/sync/\(source)",
            body: EmptyJSONBody(),
            as: SyncResultData.self,
            timeoutInterval: 60.0
        )
    }

    func loadLlmProfileHealth(profileID: String) async throws -> AppleLlmProfileHealthData {
        let encodedID = profileID.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? profileID
        return try await authorizedGet("/api/llm/profiles/\(encodedID)/health", as: AppleLlmProfileHealthData.self)
    }

    func chooseLocalIntegrationSourcePath(integrationID: String) async throws -> AppleLocalIntegrationPathSelectionData {
        let encodedID = integrationID.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? integrationID
        return try await authorizedPost("/api/integrations/\(encodedID)/path-dialog", body: EmptyJSONBody(), as: AppleLocalIntegrationPathSelectionData.self)
    }

    func updateLlmSettings(patch: [String: JSONValue]) async throws -> AppleSettingsData {
        let payload: [String: [String: JSONValue]] = ["llm": patch]
        let settings = try await authorizedPatch("/api/settings", body: payload, as: AppleSettingsData.self)
        operatorSettings = settings
        return settings
    }

    func normalizeDomainHint(_ input: String) -> String {
        embeddedBridge.domainHelpersBridge.normalizeDomainHint(
            input.trimmingCharacters(in: .whitespacesAndNewlines)
        )
    }

    func normalizePairingTokenInput(_ input: String) -> String {
        embeddedBridge.linkingSettingsBridge.normalizePairingTokenInput(input)
    }

    func collectRemoteRoutes(
        syncBaseURL: String?,
        tailscaleBaseURL: String?,
        lanBaseURL: String?,
        publicBaseURL: String?
    ) -> [(label: String, baseURL: String)] {
        embeddedBridge.linkingSettingsBridge.collectRemoteRoutes(
            syncBaseURL: syncBaseURL,
            tailscaleBaseURL: tailscaleBaseURL,
            lanBaseURL: lanBaseURL,
            publicBaseURL: publicBaseURL
        )
        .map { (label: $0.label, baseURL: $0.baseURL) }
    }

    func setBaseURLOverride(_ value: String?) {
        let trimmed = value?.trimmingCharacters(in: .whitespacesAndNewlines)
        if let trimmed, !trimmed.isEmpty {
            let defaults = UserDefaults.standard
            if let url = URL(string: trimmed),
               let host = url.host?.lowercased() {
                if host.hasSuffix(".ts.net") {
                    defaults.set(trimmed, forKey: "vel_tailscale_url")
                    defaults.set(trimmed, forKey: "tailscale_base_url")
                    defaults.removeObject(forKey: "vel_base_url")
                    defaults.removeObject(forKey: "base_url")
                    defaults.removeObject(forKey: "vel_lan_base_url")
                    defaults.removeObject(forKey: "lan_base_url")
                    return
                }
                if Self.isPrivateNetworkHost(host) {
                    defaults.set(trimmed, forKey: "vel_lan_base_url")
                    defaults.set(trimmed, forKey: "lan_base_url")
                    defaults.removeObject(forKey: "vel_base_url")
                    defaults.removeObject(forKey: "base_url")
                    return
                }
            }
            defaults.set(trimmed, forKey: "vel_base_url")
            defaults.set(trimmed, forKey: "base_url")
        } else {
            let defaults = UserDefaults.standard
            defaults.removeObject(forKey: "vel_tailscale_url")
            defaults.removeObject(forKey: "tailscale_base_url")
            defaults.removeObject(forKey: "vel_base_url")
            defaults.removeObject(forKey: "base_url")
            defaults.removeObject(forKey: "vel_lan_base_url")
            defaults.removeObject(forKey: "lan_base_url")
        }
    }

    func clearError() {
        errorMessage = nil
    }

    func issuePairingToken(
        scopes: LinkScopeData,
        targetWorker: WorkerPresenceData?
    ) async throws -> PairingTokenData {
        let bootstrap = try await ensureLinkingBootstrap()
        let packet = embeddedBridge.linkingRequestBridge.preparePairingTokenIssueRequest(
            issuedByNodeID: bootstrap.node_id,
            targetNodeID: targetWorker?.node_id,
            targetNodeDisplayName: targetWorker?.node_display_name,
            targetBaseURL: preferredRemoteBaseURL(
                syncBaseURL: targetWorker?.sync_base_url,
                tailscaleBaseURL: targetWorker?.tailscale_base_url,
                lanBaseURL: targetWorker?.lan_base_url,
                publicBaseURL: nil
            )
        )
        let request = PairingTokenIssueRequestData(
            issued_by_node_id: packet.issuedByNodeID,
            ttl_seconds: nil,
            scopes: scopes,
            target_node_id: packet.targetNodeID,
            target_node_display_name: packet.targetNodeDisplayName,
            target_base_url: packet.targetBaseURL
        )
        let token = try await client.issuePairingToken(request)
        await refresh()
        return token
    }

    func redeemPairingToken(
        tokenCode: String,
        requestedScopes: LinkScopeData
    ) async throws -> LinkedNodeData {
        let identity = try companionTrustStore.loadOrCreatePhoneIdentity(
            deviceClass: Self.companionDeviceClass(),
            displayName: Self.defaultCompanionDisplayName()
        )
        phoneCompanionIdentity = identity
        let enrollment = try await client.redeemCompanionPairingToken(
            CompanionEnrollmentRedeemRequestData(
                token_code: tokenCode,
                companion_node_id: identity.node_id,
                companion_display_name: identity.node_display_name,
                companion_kind: identity.companion_kind,
                requested_scopes: requestedScopes,
            )
        )
        let linkedNode = enrollment.linked_node
        trustedAuthority = try companionTrustStore.saveTrustedAuthority(
            from: enrollment.authority_bootstrap_artifact,
            companionAccessToken: enrollment.companion_access_token,
            reachability: isReachable ? "reachable" : "unknown"
        )
        VelEndpointResolver.replaceDiscoveredBaseURLs(
            Self.uniqueBaseURLs([
                [client.baseURL],
                Self.trustedAuthorityBaseURLs(from: enrollment.authority_bootstrap_artifact),
            ])
        )
        let updatedLinkedNodes = [linkedNode] + linkedNodes.filter { $0.node_id != linkedNode.node_id }
        self.linkedNodes = updatedLinkedNodes
        offlineStore.saveCachedLinkedNodes(updatedLinkedNodes)
        await refresh()
        companionPairingFeedback = Self.companionPairingFeedback(
            authorityName: trustedAuthority?.authority_display_name
                ?? enrollment.authority_bootstrap_artifact.trusted_node_display_name,
            requestedScopes: requestedScopes,
            grantedScopes: linkedNode.scopes
        )
        return linkedNode
    }

    func handlePairingURL(_ url: URL) async {
        if await handleRouteURL(url) {
            return
        }
        guard url.scheme == "vel", url.host == "pair" else {
            return
        }
        let routeURLs = Self.pairingRouteURLs(from: url)
        var redeemCandidates: [URL]
        if !routeURLs.isEmpty {
            VelEndpointResolver.replaceDiscoveredBaseURLs(routeURLs)
            redeemCandidates = VelEndpointResolver.phonePairingBaseURLs(routeURLs)
            guard !redeemCandidates.isEmpty else {
                errorMessage = "Pairing link only included localhost routes. Regenerate the QR after the desktop advertises a LAN or Tailscale URL."
                return
            }
        } else {
            VelEndpointResolver.clearDiscoveredBaseURLs()
            redeemCandidates = [client.baseURL]
        }

        let tokenInput = Self.pairingTokenInput(from: url) ?? url.absoluteString
        let tokenCode = normalizePairingTokenInput(tokenInput)
        guard !tokenCode.isEmpty else {
            errorMessage = "Pairing link did not contain a key."
            return
        }

        var lastError: Error?
        for candidate in redeemCandidates {
            client.baseURL = candidate
            print("Vel pairing: attempting companion redeem via \(candidate.absoluteString)")
            do {
                let linked = try await redeemPairingToken(
                    tokenCode: tokenCode,
                    requestedScopes: Self.defaultCompanionPairingScopes()
                )
                print("Vel pairing: companion redeem succeeded via \(candidate.absoluteString)")
                errorMessage = companionPairingFeedback
                    ?? "Phone paired as \(linked.node_display_name). Open System to review trust and granted access."
                return
            } catch {
                print("Vel pairing: companion redeem failed via \(candidate.absoluteString): \(error.localizedDescription)")
                lastError = error
                if !Self.shouldTryNextPairingRoute(after: error) {
                    break
                }
            }
        }

        if let lastError {
            errorMessage = userFacingErrorMessage(lastError, context: "Could not pair from the scanned link.")
        } else {
            errorMessage = "Could not pair from the scanned link. No reachable pairing route was available."
        }
    }

    private func handleRouteURL(_ url: URL) async -> Bool {
        guard url.scheme == "vel",
              ["route", "configure-route", "endpoint"].contains(url.host ?? ""),
              let components = URLComponents(url: url, resolvingAgainstBaseURL: false)
        else {
            return false
        }

        var routeURLs: [URL] = []
        func append(_ value: String?) {
            guard let value = value?.trimmingCharacters(in: .whitespacesAndNewlines),
                  let routeURL = URL(string: value),
                  ["http", "https"].contains(routeURL.scheme?.lowercased() ?? ""),
                  !routeURLs.contains(routeURL)
            else { return }
            routeURLs.append(routeURL)
        }

        for item in components.queryItems ?? [] {
            switch item.name {
            case "url", "base_url", "lan_url", "vel_lan_base_url", "route":
                append(item.value)
            default:
                continue
            }
        }

        guard let routeURL = routeURLs.first else {
            errorMessage = "Route link did not include a valid Vel base URL."
            return true
        }

        let defaults = UserDefaults.standard
        defaults.set(routeURL.absoluteString, forKey: "vel_lan_base_url")
        defaults.set(routeURL.absoluteString, forKey: "lan_base_url")
        VelEndpointResolver.replaceDiscoveredBaseURLs(routeURLs)
        client.baseURL = routeURL
        errorMessage = "Configured Vel route: \(routeURL.absoluteString)"
        await refresh()
        return true
    }

    func userFacingErrorMessage(_ error: Error, context: String? = nil) -> String {
        let detail: String

        switch error {
        case let clientError as VelClientError:
            detail = clientError.errorDescription ?? clientError.description
        case let urlError as URLError:
            switch urlError.code {
            case .cannotConnectToHost:
                let host = urlError.failingURL?.host ?? activeBaseURL ?? "configured Vel endpoint"
                detail = "Could not connect to \(host). Make sure `veld` is running and that the Apple client is pointed at a reachable base URL."
            case .notConnectedToInternet:
                detail = "This device is offline. Reconnect to the network or point the app at a reachable Vel endpoint."
            case .timedOut:
                detail = "The Vel endpoint timed out before responding."
            default:
                detail = urlError.localizedDescription
            }
        default:
            detail = error.localizedDescription
        }

        guard let context, !context.isEmpty else { return detail }
        return "\(context) \(detail)"
    }

    func revokeLinkedNode(nodeID: String) async throws {
        _ = try await client.revokeLinkedNode(nodeID: nodeID)
        let updatedLinkedNodes = linkedNodes.filter { $0.node_id != nodeID }
        linkedNodes = updatedLinkedNodes
        offlineStore.saveCachedLinkedNodes(updatedLinkedNodes)
        await refresh()
    }

    var discoveredWorkers: [WorkerPresenceData] {
        guard let bootstrap = clusterBootstrap else { return [] }
        let linkedNodeIDs = Set(linkedNodes.filter { $0.status == .linked }.map(\.node_id))
        let candidates = clusterWorkers?.workers ?? fallbackDiscoveredWorkers
        return candidates.filter { worker in
            worker.node_id != bootstrap.node_id && !linkedNodeIDs.contains(worker.node_id)
        }
    }

    var localIncomingLinkingPrompt: LinkingPromptData? {
        guard let bootstrap = clusterBootstrap else { return nil }
        return clusterWorkers?.workers.first(where: { $0.node_id == bootstrap.node_id })?.incoming_linking_prompt
    }

    private func performAction(
        queuedMessage: String,
        remote: () async throws -> Void,
        queueFallback: () -> Void
    ) async {
        do {
            try await remote()
            pendingActionCount = offlineStore.pendingActionCount()
            await refresh()
        } catch {
            queueFallback()
            applyCachedState()
            errorMessage = queuedMessage
        }
    }

    private func applyCachedState() {
        context = offlineStore.cachedContext()
        now = offlineStore.cachedNow()
        nudges = offlineStore.cachedNudgesApplyingPendingActions()
        commitments = offlineStore.cachedCommitmentsApplyingPendingActions()
        projects = offlineStore.cachedProjects()
        actionItems = offlineStore.cachedActionItems()
        actionInboxOrigin = actionItems.isEmpty ? .unavailable : .cached
        linkedNodes = offlineStore.cachedLinkedNodes()
        signals = offlineStore.cachedSignals()
        morningDailyLoop = offlineStore.cachedDailyLoopSession(phase: .morningOverview)
        standupDailyLoop = offlineStore.cachedDailyLoopSession(phase: .standup)
        pendingActionCount = offlineStore.pendingActionCount()
    }

    private func loadClusterWorkers(
        activeCandidate: URL,
        localBootstrap: ClusterBootstrapData,
        companionAccessUsed: Bool
    ) async -> (workers: ClusterWorkersData?, fallbackWorkers: [WorkerPresenceData], message: String?) {
        do {
            if companionAccessUsed, let companionHeaders = companionReadHeaders() {
                let workers = try await authorizedGet(
                    "/v1/linking/companions/cluster/workers",
                    as: ClusterWorkersData.self,
                    additionalHeaders: companionHeaders
                )
                return (workers, [], nil)
            }
            return (try await client.clusterWorkers(), [], nil)
        } catch {
            if companionAccessUsed {
                return (nil, [], clusterWorkersFeedback(for: error, fallbackCount: 0))
            }
            let fallbackWorkers = await loadFallbackDiscoveredWorkers(
                activeCandidate: activeCandidate,
                localBootstrap: localBootstrap
            )
            return (nil, fallbackWorkers, clusterWorkersFeedback(for: error, fallbackCount: fallbackWorkers.count))
        }
    }

    private func loadFallbackDiscoveredWorkers(
        activeCandidate: URL,
        localBootstrap: ClusterBootstrapData
    ) async -> [WorkerPresenceData] {
        let candidateURLs = VelEndpointResolver.discoveredBaseURLs()
            .filter { $0 != activeCandidate }

        guard !candidateURLs.isEmpty else { return [] }

        var workers: [WorkerPresenceData] = []
        var seenNodeIDs: Set<String> = []
        let now = Int(Date().timeIntervalSince1970)

        for candidateURL in candidateURLs {
            let probeClient = VelClient(
                baseURL: candidateURL,
                configuration: client.configuration
            )
            guard let bootstrap = try? await probeClient.discoveryBootstrap() else {
                continue
            }
            guard bootstrap.node_id != localBootstrap.node_id else { continue }
            guard seenNodeIDs.insert(bootstrap.node_id).inserted else { continue }

            workers.append(
                WorkerPresenceData(
                    worker_id: "discovered:\(bootstrap.node_id)",
                    node_id: bootstrap.node_id,
                    node_display_name: bootstrap.node_display_name,
                    client_kind: nil,
                    client_version: nil,
                    protocol_version: nil,
                    build_id: nil,
                    worker_classes: [],
                    capabilities: bootstrap.capabilities ?? [],
                    status: "discovered",
                    queue_depth: 0,
                    reachability: "reachable",
                    latency_class: "unknown",
                    compute_class: "unknown",
                    power_class: "unknown",
                    recent_failure_rate: 0,
                    tailscale_preferred: bootstrap.tailscale_base_url != nil,
                    last_heartbeat_at: now,
                    started_at: nil,
                    sync_base_url: bootstrap.sync_base_url,
                    sync_transport: bootstrap.sync_transport,
                    tailscale_base_url: bootstrap.tailscale_base_url,
                    preferred_tailnet_endpoint: bootstrap.tailscale_base_url,
                    tailscale_reachable: bootstrap.tailscale_base_url != nil,
                    lan_base_url: bootstrap.lan_base_url,
                    localhost_base_url: bootstrap.localhost_base_url,
                    ping_ms: nil,
                    sync_status: "discovered_via_public_bootstrap",
                    last_upstream_sync_at: nil,
                    last_downstream_sync_at: nil,
                    last_sync_error: nil,
                    incoming_linking_prompt: nil,
                    capacity: WorkerCapacityData(
                        max_concurrency: 0,
                        current_load: 0,
                        available_concurrency: 0
                    )
                )
            )
        }

        return workers
    }

    private func clusterWorkersFeedback(for error: Error, fallbackCount: Int) -> String {
        if let clientError = error as? VelClientError {
            switch clientError {
            case let .http(statusCode, _) where statusCode == 401 || statusCode == 403:
                let hasOperatorToken = UserDefaults.standard
                    .string(forKey: "vel_operator_token")?
                    .trimmingCharacters(in: .whitespacesAndNewlines)
                    .isEmpty == false
                if fallbackCount > 0 {
                    return "Showing \(fallbackCount) companion node\(fallbackCount == 1 ? "" : "s") from public discovery. Add operator access to load full worker presence."
                }
                if hasOperatorToken {
                    return "Companion routes were discovered, but node presence was rejected by /v1/cluster/workers. Re-save Operator access and refresh."
                }
                return "Companion routes were discovered, but node presence needs operator access. Add an operator token in System -> Operator access."
            default:
                break
            }
        }

        if fallbackCount > 0 {
            return "Showing \(fallbackCount) companion node\(fallbackCount == 1 ? "" : "s") from public discovery while worker presence is unavailable."
        }

        return "Companion routes were discovered, but node presence could not load. \(error.localizedDescription)"
    }

    private func appShellFeedback(scenario: String, detail: String? = nil) -> String? {
        embeddedBridge.appShellFeedbackBridge.prepareAppShellFeedback(
            scenario: scenario,
            detail: detail
        )?.message
    }

    private func currentDailyLoopSessionDate() -> String {
        let formatter = DateFormatter()
        formatter.calendar = Calendar(identifier: .gregorian)
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.dateFormat = "yyyy-MM-dd"
        return formatter.string(from: Date())
    }

    private static func isPrivateNetworkHost(_ host: String) -> Bool {
        if host == "localhost" || host == "127.0.0.1" || host == "::1" {
            return true
        }
        let octets = host.split(separator: ".").compactMap { Int($0) }
        guard octets.count == 4 else { return false }
        switch (octets[0], octets[1]) {
        case (10, _):
            return true
        case (172, 16...31):
            return true
        case (192, 168):
            return true
        case (100, 64...127):
            return true
        default:
            return false
        }
    }

    private func companionReadHeaders() -> [String: String]? {
        guard let identity = phoneCompanionIdentity,
              let trustedAuthority,
              trustedAuthority.granted_scopes.read_context,
              let accessToken = trustedAuthority.companion_access_token?.trimmingCharacters(in: .whitespacesAndNewlines),
              !accessToken.isEmpty else {
            return nil
        }
        return [
            "x-vel-companion-node-id": identity.node_id,
            "x-vel-companion-token": accessToken,
        ]
    }

    private func authorizedGet<T: Decodable>(
        _ path: String,
        as type: T.Type,
        additionalHeaders: [String: String] = [:]
    ) async throws -> T {
        try await authorizedRequest(
            path,
            method: "GET",
            body: Optional<EmptyJSONBody>.none,
            as: type,
            additionalHeaders: additionalHeaders
        )
    }

    private func authorizedPost<T: Decodable, B: Encodable>(
        _ path: String,
        body: B,
        as type: T.Type = T.self,
        timeoutInterval: TimeInterval? = nil
    ) async throws -> T {
        try await authorizedRequest(
            path,
            method: "POST",
            body: body,
            as: type,
            timeoutInterval: timeoutInterval
        )
    }

    private func authorizedPatch<T: Decodable, B: Encodable>(
        _ path: String,
        body: B,
        as type: T.Type = T.self
    ) async throws -> T {
        try await authorizedRequest(path, method: "PATCH", body: body, as: type)
    }

    private func authorizedRequest<T: Decodable, B: Encodable>(
        _ path: String,
        method: String,
        body: B?,
        as type: T.Type,
        additionalHeaders: [String: String] = [:],
        timeoutInterval: TimeInterval? = nil
    ) async throws -> T {
        guard let url = URL(string: path, relativeTo: client.baseURL) else {
            throw VelClientError.apiError("Invalid URL path: \(path)")
        }

        var request = URLRequest(url: url)
        request.timeoutInterval = timeoutInterval ?? 5.0
        request.httpMethod = method
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        if body != nil {
            request.setValue("application/json", forHTTPHeaderField: "Content-Type")
            request.httpBody = try JSONEncoder().encode(body)
        }

        if let bearerToken = client.configuration.bearerToken?.trimmingCharacters(in: .whitespacesAndNewlines),
           !bearerToken.isEmpty {
            request.setValue("Bearer \(bearerToken)", forHTTPHeaderField: "Authorization")
        }

        if let operatorToken = client.configuration.operatorToken?.trimmingCharacters(in: .whitespacesAndNewlines),
           !operatorToken.isEmpty {
            request.setValue(operatorToken, forHTTPHeaderField: "x-vel-operator-token")
        }
        for (name, value) in additionalHeaders {
            request.setValue(value, forHTTPHeaderField: name)
        }

        let (data, response) = try await URLSession.shared.data(for: request)
        guard let http = response as? HTTPURLResponse else {
            throw VelClientError.apiError("No response")
        }
        guard (200..<300).contains(http.statusCode) else {
            throw VelClientError.http(statusCode: http.statusCode, message: String(data: data, encoding: .utf8) ?? "")
        }

        let envelope = try JSONDecoder().decode(APIEnvelope<T>.self, from: data)
        guard envelope.ok, let payload = envelope.data else {
            throw VelClientError.apiError(envelope.error?.message ?? "No data")
        }
        return payload
    }

    private struct EmptyJSONBody: Codable {}

    private struct OfflineRequestEnvelope: Codable {
        let kind: String
        let payload: String
    }

    private struct OfflineRequestPacket: Decodable {
        let kind: String
        let payload: String
        let ready: Bool
        let reason: String?
    }

    private func enqueuePreparedQueuedAction(kind: String, targetID: String?, text: String?, minutes: Int?) {
        guard let packet = embeddedBridge.queuedActionBridge.packageQueuedAction(
            kind: kind,
            targetID: targetID,
            text: text,
            minutes: minutes
        ),
        let queuedKind = QueuedAction.Kind(rawValue: packet.queueKind) else {
            return
        }

        switch queuedKind {
        case .captureCreate:
            offlineStore.enqueueCaptureCreate(text: packet.text ?? "")
        case .commitmentCreate:
            offlineStore.enqueueCommitmentCreate(text: packet.text ?? "")
        case .commitmentDone:
            if let targetID = packet.targetID {
                offlineStore.enqueueCommitmentDone(id: targetID)
            }
        case .nudgeDone:
            if let targetID = packet.targetID {
                offlineStore.enqueueNudgeDone(id: targetID)
            }
        case .nudgeSnooze:
            if let targetID = packet.targetID {
                offlineStore.enqueueNudgeSnooze(id: targetID, minutes: packet.minutes ?? 10)
            }
        }
    }

    private func packageOfflineRequestPayload(kind: String, payload: String) -> String {
        guard let encoded = try? JSONEncoder().encode(
            OfflineRequestEnvelope(kind: kind, payload: payload)
        ), let json = String(data: encoded, encoding: .utf8)
        else {
            return payload
        }

        let packaged = embeddedBridge.offlineRequestBridge.packageOfflineRequest(json)
        guard let parsed = parseOfflineRequestPacket(from: packaged), parsed.ready else {
            return payload
        }

        if !parsed.payload.isEmpty { return parsed.payload }
        if let reason = parsed.reason, !reason.isEmpty {
            return "\(payload)\noffline_request_reason:\(reason)"
        }
        return payload
    }

    private func parseOfflineRequestPacket(from value: String) -> OfflineRequestPacket? {
        guard let data = value.data(using: .utf8) else { return nil }
        return try? JSONDecoder().decode(OfflineRequestPacket.self, from: data)
    }

    private func preferredRemoteBaseURL(
        syncBaseURL: String?,
        tailscaleBaseURL: String?,
        lanBaseURL: String?,
        publicBaseURL: String?
    ) -> String? {
        collectRemoteRoutes(
            syncBaseURL: syncBaseURL,
            tailscaleBaseURL: tailscaleBaseURL,
            lanBaseURL: lanBaseURL,
            publicBaseURL: publicBaseURL
        ).first?.baseURL
    }

    private func ensureLinkingBootstrap() async throws -> ClusterBootstrapData {
        if let clusterBootstrap, isReachable {
            return clusterBootstrap
        }

        await refresh()

        if let clusterBootstrap, isReachable {
            return clusterBootstrap
        }

        if let errorMessage, !errorMessage.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            throw VelClientError.apiError(errorMessage)
        }

        throw VelClientError.apiError(
            "Vel is not reachable. Pairing requires a live daemon connection before it can issue or redeem a token."
        )
    }

    private func loadCompanionTrustState() {
        do {
            phoneCompanionIdentity = try companionTrustStore.loadOrCreatePhoneIdentity(
                deviceClass: Self.companionDeviceClass(),
                displayName: Self.defaultCompanionDisplayName()
            )
            trustedAuthority = try companionTrustStore.trustedAuthority()
        } catch {
            errorMessage = userFacingErrorMessage(error, context: "Could not load phone companion trust state.")
        }
    }

    private static func defaultCompanionPairingScopes() -> LinkScopeData {
        LinkScopeData(
            read_context: true,
            write_safe_actions: true,
            execute_repo_tasks: false
        )
    }

    private static func companionPairingFeedback(
        authorityName: String,
        requestedScopes: LinkScopeData,
        grantedScopes: LinkScopeData
    ) -> String {
        let granted = scopeLabels(grantedScopes)
        let missing = scopeLabels(
            LinkScopeData(
                read_context: requestedScopes.read_context && !grantedScopes.read_context,
                write_safe_actions: requestedScopes.write_safe_actions && !grantedScopes.write_safe_actions,
                execute_repo_tasks: requestedScopes.execute_repo_tasks && !grantedScopes.execute_repo_tasks
            )
        )
        let grantedText = granted.isEmpty ? "no active scopes" : granted.joined(separator: ", ")
        if missing.isEmpty {
            return "Paired with \(authorityName). Granted access: \(grantedText)."
        }
        return "Paired with \(authorityName). Granted access: \(grantedText). Request updated access for \(missing.joined(separator: ", "))."
    }

    private static func scopeLabels(_ scopes: LinkScopeData) -> [String] {
        var labels: [String] = []
        if scopes.read_context { labels.append("read_context") }
        if scopes.write_safe_actions { labels.append("write_safe_actions") }
        if scopes.execute_repo_tasks { labels.append("execute_repo_tasks") }
        return labels
    }

    private static func pairingRouteURLs(from url: URL) -> [URL] {
        guard let components = URLComponents(url: url, resolvingAgainstBaseURL: false) else {
            return []
        }
        var urls: [URL] = []
        func append(_ value: String?) {
            guard let value, let url = URL(string: value), !urls.contains(url) else { return }
            urls.append(url)
        }

        for item in components.queryItems ?? [] {
            switch item.name {
            case "url", "sync_url", "tailscale_url", "lan_url", "localhost_url", "public_url":
                append(item.value)
            case "route":
                append(item.value?.split(separator: "|", maxSplits: 1).last.map(String.init))
            default:
                continue
            }
        }
        return urls
    }

    private static func pairingTokenInput(from url: URL) -> String? {
        guard let components = URLComponents(url: url, resolvingAgainstBaseURL: false) else {
            return nil
        }
        for item in components.queryItems ?? [] {
            switch item.name {
            case "key", "token", "token_code", "pairing_token", "pairing_key":
                let value = item.value?.trimmingCharacters(in: .whitespacesAndNewlines)
                if let value, !value.isEmpty {
                    return value
                }
            default:
                continue
            }
        }
        return nil
    }

    private static func shouldTryNextPairingRoute(after error: Error) -> Bool {
        if let clientError = error as? VelClientError {
            switch clientError {
            case let .http(statusCode, _) where (400..<500).contains(statusCode):
                return false
            case .http, .apiError, .decoding:
                return true
            }
        }
        return true
    }

    private static func companionDeviceClass() -> String {
        #if os(watchOS)
        return "watch"
        #elseif os(iOS)
        if UIDevice.current.userInterfaceIdiom == .pad {
            return "ipad"
        }
        return "iphone"
        #else
        return "phone"
        #endif
    }

    private static func defaultCompanionDisplayName() -> String {
        #if canImport(UIKit)
        return UIDevice.current.name
        #else
        return Host.current().localizedName ?? "iPhone companion"
        #endif
    }
}

struct AppleThreadContinuationData: Codable, Sendable {
    let escalation_reason: String
    let continuation_context: JSONValue
    let review_requirements: [String]
    let bounded_capability_state: String
    let continuation_category: NowHeaderBucketKindData
    let open_target: String
}

struct AppleConversationContinuationData: Codable, Sendable {
    let thread_id: String
    let thread_type: String
    let lifecycle_stage: String?
    let continuation: AppleThreadContinuationData
}

struct AppleConversationData: Codable, Sendable, Identifiable {
    let id: String
    let title: String?
    let kind: String
    let pinned: Bool
    let archived: Bool
    let call_mode_active: Bool
    let created_at: Int
    let updated_at: Int
    let message_count: Int
    let last_message_at: Int?
    let project_label: String?
    let continuation: AppleConversationContinuationData?
}

struct AppleMessageData: Codable, Sendable, Identifiable {
    let id: String
    let conversation_id: String
    let role: String
    let kind: String
    let content: JSONValue
    let status: String?
    let importance: String?
    let created_at: Int
    let updated_at: Int?
}

struct AppleSettingsData: Codable, Sendable {
    let timezone: String?
    let node_display_name: String?
    let writeback_enabled: Bool?
    let tailscale_base_url: String?
    let lan_base_url: String?
    let llm: AppleLlmSettingsData?
    let web_settings: AppleWebSettingsData?
    let core_settings: AppleCoreSettingsData?
}

struct AppleWebSettingsData: Codable, Sendable {
    let dense_rows: Bool
    let tabular_numbers: Bool
    let reduced_motion: Bool
    let strong_focus: Bool
    let docked_action_bar: Bool
}

struct AppleCoreSettingsData: Codable, Sendable {
    let user_display_name: String?
    let developer_mode: Bool
    let bypass_setup_gate: Bool
}

struct AppleLlmSettingsData: Codable, Sendable {
    let models_dir: String
    let default_chat_profile_id: String?
    let fallback_chat_profile_id: String?
    let profiles: [AppleLlmProfileSettingsData]
}

struct AppleLlmProfileSettingsData: Codable, Sendable, Identifiable {
    let id: String
    let provider: String
    let base_url: String
    let model: String
    let context_window: Int?
    let enabled: Bool
    let editable: Bool
    let has_api_key: Bool?
}

struct AppleLlmProfileHealthData: Codable, Sendable {
    let profile_id: String
    let healthy: Bool
    let message: String
}

struct AppleIntegrationGuidanceData: Codable, Sendable {
    let title: String
    let detail: String
    let action: String
}

struct AppleIntegrationCalendarData: Codable, Sendable, Identifiable {
    let id: String
    let summary: String
    let primary: Bool
    let sync_enabled: Bool
    let display_enabled: Bool
}

struct AppleGoogleCalendarIntegrationData: Codable, Sendable {
    let configured: Bool
    let connected: Bool
    let has_client_id: Bool
    let has_client_secret: Bool
    let calendars: [AppleIntegrationCalendarData]
    let all_calendars_selected: Bool
    let last_sync_at: Int?
    let last_sync_status: String?
    let last_error: String?
    let last_item_count: Int?
    let guidance: AppleIntegrationGuidanceData?
}

struct AppleTodoistWriteCapabilitiesData: Codable, Sendable {
    let completion_status: Bool
    let due_date: Bool
    let tags: Bool
}

struct AppleTodoistIntegrationData: Codable, Sendable {
    let configured: Bool
    let connected: Bool
    let has_api_token: Bool
    let last_sync_at: Int?
    let last_sync_status: String?
    let last_error: String?
    let last_item_count: Int?
    let guidance: AppleIntegrationGuidanceData?
    let write_capabilities: AppleTodoistWriteCapabilitiesData
}

struct AppleLocalIntegrationData: Codable, Sendable {
    let configured: Bool
    let source_path: String?
    let selected_paths: [String]?
    let available_paths: [String]?
    let internal_paths: [String]?
    let suggested_paths: [String]
    let source_kind: String
    let last_sync_at: Int?
    let last_sync_status: String?
    let last_error: String?
    let last_item_count: Int?
    let guidance: AppleIntegrationGuidanceData?
}

struct AppleLocalIntegrationPathSelectionData: Codable, Sendable {
    let source_path: String?
}

struct AppleIntegrationsData: Codable, Sendable {
    let google_calendar: AppleGoogleCalendarIntegrationData
    let todoist: AppleTodoistIntegrationData
    let activity: AppleLocalIntegrationData
    let health: AppleLocalIntegrationData
    let git: AppleLocalIntegrationData
    let messaging: AppleLocalIntegrationData
    let reminders: AppleLocalIntegrationData
    let notes: AppleLocalIntegrationData
    let transcripts: AppleLocalIntegrationData
}

struct AppleGoogleCalendarAuthStartData: Codable, Sendable {
    let auth_url: String
}

struct AppleIntegrationConnectionSettingRefData: Codable, Sendable, Identifiable {
    var id: String { "\(setting_key):\(created_at)" }

    let setting_key: String
    let setting_value: String
    let created_at: Int
}

struct AppleIntegrationConnectionData: Codable, Sendable, Identifiable {
    let id: String
    let family: String
    let provider_key: String
    let status: String
    let display_name: String
    let account_ref: String?
    let metadata: JSONValue
    let created_at: Int
    let updated_at: Int
    let setting_refs: [AppleIntegrationConnectionSettingRefData]
}
