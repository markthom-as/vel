import AVFoundation
#if canImport(AlarmKit)
import AlarmKit
#endif
#if canImport(AppIntents)
import AppIntents
#endif
import PhotosUI
import Speech
import SwiftUI
import UniformTypeIdentifiers
import VelApplePlatform
import VelApplication
import VelAPI
import VelEmbeddedBridge
import VelDomain
import VelFeatureFlags
#if canImport(UIKit)
import UIKit
#endif

private enum AppleUILayout {
    static let minimumTouchTarget: CGFloat = 44
    static let compactControlHeight: CGFloat = 36
}

private enum AppleSurface: String, Hashable, CaseIterable, Identifiable {
    case now
    case threads
    case system

    var id: String { rawValue }

    var title: String {
        switch self {
        case .now:
            return "Now"
        case .threads:
            return "Threads"
        case .system:
            return "System"
        }
    }

    var systemImage: String {
        switch self {
        case .now:
            return "calendar.badge.checkmark"
        case .threads:
            return "bubble.left.and.bubble.right.fill"
        case .system:
            return "gearshape.fill"
        }
    }
}

private struct CaptureDraftSeed: Equatable {
    let id: UUID
    let transcript: String
    let note: String

    init(transcript: String, note: String = "") {
        id = UUID()
        self.transcript = transcript
        self.note = note
    }
}

private enum QuickEntrySurface: String, Identifiable {
    case capture
    case voice

    var id: String { rawValue }
}

private enum TaskEditorSheet: Identifiable {
    case edit(NowTaskLaneItemData)

    var id: String {
        switch self {
        case .edit(let item):
            return "edit-\(item.id)"
        }
    }
}

private enum SystemLaunchSection: String, Hashable, Identifiable {
    case overview
    case linking

    var id: String { rawValue }

    var sectionAnchor: String {
        "settings-\(rawValue)"
    }
}

private enum AppleSystemSection: String, Hashable, CaseIterable, Identifiable {
    case core
    case overview
    case operations
    case integrations
    case control
    case preferences

    var id: String { rawValue }

    var title: String {
        switch self {
        case .core:
            return "Core"
        case .overview:
            return "Overview"
        case .operations:
            return "Operations"
        case .integrations:
            return "Integrations"
        case .control:
            return "Control"
        case .preferences:
            return "Preferences"
        }
    }

    var systemImage: String {
        switch self {
        case .core:
            return "bolt.horizontal.circle"
        case .overview:
            return "checkmark.shield"
        case .operations:
            return "terminal"
        case .integrations:
            return "square.stack.3d.up"
        case .control:
            return "switch.2"
        case .preferences:
            return "slider.horizontal.3"
        }
    }

    var description: String {
        switch self {
        case .core:
            return "Identity, route selection, and trust links."
        case .overview:
            return "Current runtime posture and near-horizon state."
        case .operations:
            return "Bridge diagnostics and supervised runtime controls."
        case .integrations:
            return "Shared backend and provider posture."
        case .control:
            return "Projects and runtime capability scope."
        case .preferences:
            return "Appearance, accessibility, and shipped guidance."
        }
    }

    var subsections: [AppleSystemSubsection] {
        AppleSystemSubsection.allCases.filter { $0.section == self }
    }
}

private enum AppleSystemSubsection: String, Hashable, CaseIterable, Identifiable {
    case coreSettings
    case pairing
    case trust
    case horizon
    case sleep
    case activity
    case recovery
    case providers
    case accounts
    case projects
    case capabilities
    case appearance
    case accessibility
    case documentation

    var id: String { rawValue }

    var section: AppleSystemSection {
        switch self {
        case .coreSettings, .pairing:
            return .core
        case .trust, .horizon, .sleep:
            return .overview
        case .activity, .recovery:
            return .operations
        case .providers, .accounts:
            return .integrations
        case .projects, .capabilities:
            return .control
        case .appearance, .accessibility, .documentation:
            return .preferences
        }
    }

    var title: String {
        switch self {
        case .coreSettings:
            return "Core settings"
        case .pairing:
            return "Node pairing"
        case .trust:
            return "Status"
        case .horizon:
            return "Activity"
        case .sleep:
            return "Sleep"
        case .activity:
            return "Runtime activity"
        case .recovery:
            return "Recovery"
        case .providers:
            return "Providers"
        case .accounts:
            return "Accounts"
        case .projects:
            return "Projects"
        case .capabilities:
            return "Capabilities"
        case .appearance:
            return "Appearance"
        case .accessibility:
            return "Accessibility"
        case .documentation:
            return "Documentation"
        }
    }

    var description: String {
        switch self {
        case .coreSettings:
            return "Set the authority route and operator access Apple uses."
        case .pairing:
            return "Issue, redeem, and inspect trust links for companion devices."
        case .trust:
            return "See whether Vel is healthy, reachable, and grounded."
        case .horizon:
            return "Review sync freshness, queued work, and planning continuity."
        case .sleep:
            return "Manage Vel-owned wake alarms and bedtime boundary signals."
        case .activity:
            return "Inspect embedded bridge state and supervised runtime streams."
        case .recovery:
            return "Use recovery-oriented diagnostics and support references."
        case .providers:
            return "Review backend-owned provider posture from the Apple shell."
        case .accounts:
            return "Check route discovery and linked account boundary notes."
        case .projects:
            return "Inspect grounded projects synced from the authority."
        case .capabilities:
            return "Review advertised authority capabilities and scope."
        case .appearance:
            return "Apple-native visual posture and presentation choices."
        case .accessibility:
            return "System-controlled accessibility behaviors on this client."
        case .documentation:
            return "Open the shipped guides and operator references."
        }
    }

    static func initialSelection(for launchSection: SystemLaunchSection) -> AppleSystemSubsection {
        switch launchSection {
        case .overview:
            return .trust
        case .linking:
            return .pairing
        }
    }
}

struct ContentView: View {
    let appEnvironment: VelAppEnvironment
    @EnvironmentObject var store: VelClientStore
    @State private var selectedTab: AppleSurface = .now
    @State private var selectedPadSection: AppleSurface = .now
    @StateObject private var voiceModel: VoiceCaptureModel
    @State private var captureSeed: CaptureDraftSeed?
    @State private var quickEntrySurface: QuickEntrySurface?
    @State private var systemLaunchSection: SystemLaunchSection = .overview
    @State private var dockComposerText = ""

    init(appEnvironment: VelAppEnvironment, voiceOfflineStore: VelOfflineStore = VelOfflineStore()) {
        self.appEnvironment = appEnvironment
        _voiceModel = StateObject(wrappedValue: VoiceCaptureModel(
            appEnvironment: appEnvironment,
            offlineStore: voiceOfflineStore
        ))
    }

    private var capabilities: FeatureCapabilities {
        appEnvironment.featureCapabilities
    }

    @ViewBuilder
    var body: some View {
        if capabilities.supportsSplitViewWorkspace {
            iPadShell
        } else {
            iPhoneShell
        }
    }

    private var iPhoneShell: some View {
        attachQuickEntrySheet {
            NavigationStack {
                iPhoneSurfaceContent(for: selectedTab)
                    .id(selectedTab)
            }
            .tint(.orange)
            .safeAreaInset(edge: .bottom, spacing: 0) {
                FloatingComposerDock(
                    selectedSurface: $selectedTab,
                    text: $dockComposerText,
                    store: store,
                    voiceModel: voiceModel,
                    onOpenCapture: { quickEntrySurface = .capture },
                    onOpenVoice: { quickEntrySurface = .voice },
                    onSubmitText: submitDockComposerText
                )
            }
            .task {
                await store.refresh()
                voiceModel.reconcileRecoveryState(using: store)
                await voiceModel.ensurePermissionsKnown()
                await handlePendingWakeBriefing()
            }
            .onChange(of: store.isReachable) { _ in
                voiceModel.reconcileRecoveryState(using: store)
            }
            .onChange(of: store.pendingActionCount) { _ in
                voiceModel.reconcileRecoveryState(using: store)
            }
            .onChange(of: store.companionPairingFeedback) { message in
                guard message?.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty == false else { return }
                systemLaunchSection = .linking
                selectedTab = .system
                selectedPadSection = .system
            }
            .onChange(of: selectedTab) { tab in
                if tab == .threads {
                    Task { await store.refreshSignals() }
                }
            }
        }
    }

    @ViewBuilder
    private func iPhoneSurfaceContent(for surface: AppleSurface) -> some View {
        SurfaceNavigationScaffold(
            surface: surface,
            roleLabel: capabilities.roleLabel,
            subtitle: surfaceSubtitle(for: surface),
            store: store,
            headerBadges: headerBadges(for: surface),
            quickActions: {
                EmptyView()
            },
            content: {
                surfaceContent(for: surface)
            }
        )
    }

    @ToolbarContentBuilder
    private var refreshToolbarContent: some ToolbarContent {
        ToolbarItem(placement: .topBarTrailing) {
            refreshToolbarButton
        }
    }

    private var iPadShell: some View {
        attachQuickEntrySheet {
            NavigationSplitView {
                List {
                    ForEach(AppleSurface.allCases) { section in
                        Button {
                            selectedPadSection = section
                        } label: {
                            HStack {
                                Label(section.title, systemImage: section.systemImage)
                                Spacer()
                                if let badge = tabBadge(for: section) {
                                    Text("\(badge)")
                                        .font(.caption2.weight(.semibold))
                                        .foregroundStyle(.secondary)
                                        .padding(.horizontal, 7)
                                        .padding(.vertical, 3)
                                        .background(Color(uiColor: .tertiarySystemGroupedBackground), in: Capsule())
                                }
                                if selectedPadSection == section {
                                    Image(systemName: "checkmark")
                                        .font(.caption2)
                                        .foregroundStyle(.secondary)
                                }
                            }
                        }
                        .buttonStyle(.plain)
                    }
                }
                .navigationTitle("Vel")
                .toolbar {
                    ToolbarItem(placement: .topBarTrailing) {
                        refreshToolbarButton
                    }
                }
                .velCompactListStyle()
            } detail: {
                NavigationStack {
                    SurfaceNavigationScaffold(
                        surface: selectedPadSection,
                        roleLabel: capabilities.roleLabel,
                        subtitle: surfaceSubtitle(for: selectedPadSection),
                        store: store,
                        headerBadges: headerBadges(for: selectedPadSection),
                        quickActions: {
                            if selectedPadSection != .system {
                                surfaceQuickActionsMenu
                            }
                        },
                        content: {
                            surfaceContent(for: selectedPadSection)
                        }
                    )
                }
            }
            .navigationSplitViewStyle(.prominentDetail)
            .tint(.orange)
            .task {
                await store.refresh()
                voiceModel.reconcileRecoveryState(using: store)
                await voiceModel.ensurePermissionsKnown()
                await handlePendingWakeBriefing()
            }
            .onChange(of: store.isReachable) { _ in
                voiceModel.reconcileRecoveryState(using: store)
            }
            .onChange(of: store.pendingActionCount) { _ in
                voiceModel.reconcileRecoveryState(using: store)
            }
            .onChange(of: store.companionPairingFeedback) { message in
                guard message?.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty == false else { return }
                systemLaunchSection = .linking
                selectedTab = .system
                selectedPadSection = .system
            }
            .onChange(of: selectedPadSection) { section in
                if section == .system,
                   store.companionPairingFeedback?.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty != false {
                    systemLaunchSection = .overview
                }
                if section == .threads {
                    Task { await store.refreshSignals() }
                }
            }
        }
    }

    @MainActor
    private func handlePendingWakeBriefing() async {
        guard let response = VelWakeBriefingHandoff.consume() else { return }
        selectedTab = .now
        selectedPadSection = .now
        voiceModel.setResponse(response)
        await voiceModel.speakLatestResponse(using: store)
    }

    @ViewBuilder
    private func attachQuickEntrySheet<Content: View>(
        @ViewBuilder content: () -> Content
    ) -> some View {
        content().sheet(item: $quickEntrySurface) { surface in
            quickEntrySheet(for: surface)
        }
    }

    @ViewBuilder
    private func quickEntrySheet(for surface: QuickEntrySurface) -> some View {
        NavigationStack {
            switch surface {
            case .capture:
                CaptureTab(
                    store: store,
                    voiceModel: voiceModel,
                    incomingSeed: $captureSeed
                )
                .navigationTitle("Capture")
                .navigationBarTitleDisplayMode(.inline)
            case .voice:
                VoiceTab(store: store, voiceModel: voiceModel) { transcript in
                    let trimmed = transcript.trimmingCharacters(in: .whitespacesAndNewlines)
                    guard !trimmed.isEmpty else { return }
                    captureSeed = CaptureDraftSeed(transcript: trimmed)
                    quickEntrySurface = .capture
                }
                .navigationTitle("Duplex Voice")
                .navigationBarTitleDisplayMode(.inline)
            }
        }
        .toolbar {
            ToolbarItemGroup(placement: .keyboard) {
                Spacer()
                Button("Done") {
                    dismissKeyboard()
                }
            }
        }
    }

    @ViewBuilder
    private func surfaceContent(for section: AppleSurface) -> some View {
        switch section {
        case .now:
            TodayTab(
                store: store,
                voiceModel: voiceModel,
                onOpenThreads: {
                    selectedTab = .threads
                    selectedPadSection = .threads
                }
            )
        case .threads:
            ThreadsTab(
                store: store,
                voiceModel: voiceModel,
                onOpenCapture: { quickEntrySurface = .capture },
                onOpenVoice: { quickEntrySurface = .voice },
                onOpenSystem: {
                    systemLaunchSection = .overview
                    selectedTab = .system
                    selectedPadSection = .system
                },
                onOpenLinking: {
                    systemLaunchSection = .linking
                    selectedTab = .system
                    selectedPadSection = .system
                }
            )
        case .system:
            SettingsTab(appEnvironment: appEnvironment, store: store, initialSection: systemLaunchSection)
        }
    }

    private var surfaceQuickActionsMenu: some View {
        Menu {
            Button {
                quickEntrySurface = .capture
            } label: {
                Label("Capture", systemImage: "square.and.pencil")
            }

            Button {
                quickEntrySurface = .voice
            } label: {
                Label("Voice", systemImage: "waveform")
            }

            Button {
                selectedTab = .threads
                selectedPadSection = .threads
            } label: {
                Label("Open Threads", systemImage: "bubble.left.and.bubble.right")
            }
        } label: {
            Image(systemName: "plus")
        }
    }

    private var refreshToolbarButton: some View {
        Group {
            if store.isSyncing {
                ProgressView()
                    .tint(.orange)
            } else {
                Button {
                    Task { await store.refresh() }
                } label: {
                    Image(systemName: "arrow.clockwise")
                }
            }
        }
    }

    private func tabBadge(for surface: AppleSurface) -> Int? {
        switch surface {
        case .now:
            let count = store.nudges.filter { $0.state == "active" || $0.state == "snoozed" }.count
            return count > 0 ? count : nil
        case .threads:
            let count = store.context?.context?.message_urgent_thread_count ?? 0
            return count > 0 ? count : nil
        case .system:
            return store.pendingActionCount > 0 ? store.pendingActionCount : nil
        }
    }

    private func surfaceSubtitle(for surface: AppleSurface) -> String {
        switch surface {
        case .now:
            return "Focus, commitments, and quick capture."
        case .threads:
            return "Continuity, handoff, and follow-through."
        case .system:
            return "Trust, linking, and runtime structure."
        }
    }

    private func headerBadges(for surface: AppleSurface) -> [SurfaceHeaderBadge] {
        guard surface == .now else { return [] }
        let taskLane = store.now?.task_lane
        let activeItems = activeLaneItems(from: taskLane)
        let nextItems = taskLane?.next_up ?? taskLane?.pending ?? []
        let inboxItems = taskLane?.inbox ?? []
        let backlogItems = taskLane?.if_time_allows ?? []
        let completedItems = taskLane?.completed ?? taskLane?.recent_completed ?? []
        let overdueCount = (activeItems + nextItems + inboxItems + backlogItems + completedItems)
            .filter { nowTaskLaneItemIsOverdue($0) }
            .count

        var badges: [SurfaceHeaderBadge] = [
            SurfaceHeaderBadge(id: "active", systemImage: "sparkles", count: activeItems.count, tint: .orange, accessibilityLabel: "Active tasks"),
            SurfaceHeaderBadge(id: "next", systemImage: "calendar", count: nextItems.count, tint: .secondary, accessibilityLabel: "Next tasks"),
            SurfaceHeaderBadge(id: "inbox", systemImage: "tray", count: inboxItems.count, tint: .secondary, accessibilityLabel: "Inbox tasks")
        ]
        if !backlogItems.isEmpty {
            badges.append(SurfaceHeaderBadge(id: "backlog", systemImage: "archivebox", count: backlogItems.count, tint: .secondary, accessibilityLabel: "Backlog tasks"))
        }
        if overdueCount > 0 {
            badges.append(SurfaceHeaderBadge(id: "overdue", systemImage: "clock", count: overdueCount, tint: .red, accessibilityLabel: "Overdue tasks"))
        }
        return badges
    }

    private func activeLaneItems(from taskLane: NowTaskLaneData?) -> [NowTaskLaneItemData] {
        if let activeItems = taskLane?.active_items, !activeItems.isEmpty {
            return activeItems
        }
        if let active = taskLane?.active {
            return [active]
        }
        return []
    }

    private func submitDockComposerText(_ rawText: String) {
        let text = rawText.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty else {
            quickEntrySurface = .capture
            return
        }

        let targetSurface = selectedTab
        Task {
            switch targetSurface {
            case .now:
                await store.createCommitment(text: text, commitmentKind: "todo")
            case .threads:
                _ = await store.submitAssistantEntry(text: text, conversationID: selectedThreadConversationID())
            case .system:
                await store.createCapture(text: text, type: "system_note", source: "apple_ios_system_composer")
            }
            dockComposerText = ""
        }
    }

    private func selectedThreadConversationID() -> String? {
        let value = UserDefaults.standard.string(forKey: ThreadsTab.selectedConversationDefaultsKey)?
            .trimmingCharacters(in: .whitespacesAndNewlines)
        return (value?.isEmpty ?? true) ? nil : value
    }

}

private struct TodayTab: View {
    @ObservedObject var store: VelClientStore
    @ObservedObject var voiceModel: VoiceCaptureModel
    let onOpenThreads: () -> Void

    @State private var nudgesExpanded = true
    @State private var activeExpanded = true
    @State private var nextUpExpanded = true
    @State private var inboxExpanded = false
    @State private var agentInboxExpanded = true
    @State private var selectedAgentActionID: String?
    @State private var backlogExpanded = false
    @State private var completedExpanded = false
    @State private var calendarExpanded = false
    @State private var showsHeaderFade = false
    @State private var pendingTaskCompletionIDs: Set<String> = []
    @State private var optimisticCompletedTaskIDs: Set<String> = []
    @State private var fadingCompletedTaskIDs: Set<String> = []
    @State private var locallyCompletedTaskItems: [String: NowTaskLaneItemData] = [:]
    @State private var locallyCompletedTaskOrder: [String] = []
    @State private var taskEditorSheet: TaskEditorSheet?

    private var cachedNow: NowData? {
        store.now
    }

    private var visibleNudgeBars: [NowNudgeBarData] {
        cachedNow?.nudge_bars ?? []
    }

    private var taskLane: NowTaskLaneData? {
        cachedNow?.task_lane
    }

    private var activeLaneItems: [NowTaskLaneItemData] {
        if let activeItems = taskLane?.active_items, !activeItems.isEmpty {
            return openLaneItems(activeItems)
        }
        if let active = taskLane?.active {
            return openLaneItems([active])
        }
        return []
    }

    private var nextUpLaneItems: [NowTaskLaneItemData] {
        openLaneItems(taskLane?.next_up ?? taskLane?.pending ?? [])
    }

    private var inboxLaneItems: [NowTaskLaneItemData] {
        openLaneItems(taskLane?.inbox ?? [])
    }

    private var agentInbox: InboxPresentation {
        InboxPresentation(actionItems: store.actionItems, origin: store.actionInboxOrigin)
    }

    private var laterLaneItems: [NowTaskLaneItemData] {
        openLaneItems(taskLane?.if_time_allows ?? [])
    }

    private var completedLaneItems: [NowTaskLaneItemData] {
        let serverItems = taskLane?.completed ?? taskLane?.recent_completed ?? []
        let serverIDs = Set(serverItems.map(\.id))
        let localItems = locallyCompletedTaskOrder.compactMap { id -> NowTaskLaneItemData? in
            guard !serverIDs.contains(id) else { return nil }
            return locallyCompletedTaskItems[id]
        }
        return localItems + serverItems
    }

    private var locallyCompletedTaskIDs: Set<String> {
        Set(locallyCompletedTaskItems.keys)
    }

    private var taskLaneCompletionFingerprint: String {
        let open = openLaneIDs(in: taskLane).sorted().joined(separator: ",")
        let completed = completedLaneIDs(in: taskLane).sorted().joined(separator: ",")
        return "\(open)|\(completed)"
    }

    private var laneBaseCount: Int {
        cachedNow?.progress?.base_count ?? max(1, activeLaneItems.count + nextUpLaneItems.count + completedLaneItems.count)
    }

    private var laneCompletedRatio: Double {
        min(1, max(0, cachedNow?.progress?.completed_ratio ?? (Double(completedLaneItems.count) / Double(laneBaseCount))))
    }

    private var laneOverflowRatio: Double {
        min(1, max(0, cachedNow?.progress?.backlog_ratio ?? (laterLaneItems.isEmpty ? 0 : Double(laterLaneItems.count) / Double(laneBaseCount))))
    }

    private var taskProgressLabel: String {
        let completed = cachedNow?.progress?.completed_count ?? completedLaneItems.count
        let base = cachedNow?.progress?.base_count ?? laneBaseCount
        let backlog = cachedNow?.progress?.backlog_count ?? laterLaneItems.count
        return backlog > 0 ? "\(completed)/\(base) +\(backlog)" : "\(completed)/\(base)"
    }

    private var overdueCount: Int {
        (activeLaneItems + nextUpLaneItems + inboxLaneItems + laterLaneItems + completedLaneItems)
            .filter { nowTaskLaneItemIsOverdue($0) }
            .count
    }

    private var calendarItems: [NowEventData] {
        guard let schedule = cachedNow?.schedule else { return [] }

        var items: [NowEventData] = []
        var seen: Set<String> = []

        func append(_ event: NowEventData?) {
            guard let event else { return }
            let key = "\(event.title)|\(event.start_ts)|\(event.end_ts ?? 0)"
            if seen.insert(key).inserted {
                items.append(event)
            }
        }

        schedule.upcoming_events.forEach { append($0) }
        append(schedule.next_event)

        return Array(items.prefix(6))
    }

    var body: some View {
        ScrollView {
            GeometryReader { proxy in
                Color.clear
                    .preference(
                        key: NowHeaderFadePreferenceKey.self,
                        value: proxy.frame(in: .named(NowScrollCoordinateSpace.name)).minY < -8
                    )
            }
            .frame(height: 0)

            LazyVStack(alignment: .leading, spacing: 12) {
                nowOverviewSection
                agentInboxSection
                nudgeSection
                activeTaskSection
                nextUpSection
                inboxSection
                backlogSection
                completedSection
                calendarSection
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.horizontal, 12)
            .padding(.top, 4)
            .padding(.bottom, 170)
        }
        .coordinateSpace(name: NowScrollCoordinateSpace.name)
        .modifier(TopAlignedScrollContent())
        .scrollDismissesKeyboardIfAvailable()
        .refreshable { await store.refreshNowSurfaceSources() }
        .tint(.orange)
        .sheet(item: $taskEditorSheet) { sheet in
            TaskEditorSheetView(
                mode: sheet,
                store: store,
                onComplete: { taskEditorSheet = nil }
            )
        }
        .modifier(ScrollEdgeContentMask(topHeight: showsHeaderFade ? 18 : 0, bottomHeight: 96))
        .onChange(of: taskLaneCompletionFingerprint) { _ in
            reconcileLocalCompletionState(with: store.now?.task_lane)
        }
        .onPreferenceChange(NowHeaderFadePreferenceKey.self) { value in
            guard showsHeaderFade != value else { return }
            showsHeaderFade = value
        }
        .preference(key: SurfaceHeaderFadePreferenceKey.self, value: showsHeaderFade)
    }

    @ViewBuilder
    private var nowOverviewSection: some View {
        VStack(alignment: .leading, spacing: 6) {
            nowContextSummaryLabel
            calendarSummaryLabel
            taskCompletionProgress
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.horizontal, 2)
        .padding(.top, 1)
    }

    private var nowContextSummaryLabel: some View {
        HStack(spacing: 6) {
            Text(nowDateLabel)
                .lineLimit(1)
            separatorDot
            Text(nowLocationLabel)
                .lineLimit(1)
            separatorDot
            Text(nowDeviceLabel)
                .lineLimit(1)
        }
        .font(.caption2.weight(.medium))
        .foregroundStyle(.secondary)
    }

    private var calendarSummaryLabel: some View {
        HStack(spacing: 5) {
            Image(systemName: "calendar")
                .font(.caption2)
                .foregroundStyle(.tertiary)
            if let nextEvent = calendarItems.first {
                Text("Next: \(nextEvent.title) · \(formatCalendarTime(nextEvent.start_ts))")
                    .lineLimit(1)
            } else {
                Text("Next: None")
                    .lineLimit(1)
            }
        }
        .font(.caption2)
        .foregroundStyle(.secondary)
    }

    private var separatorDot: some View {
        Text("•")
            .foregroundStyle(.tertiary)
    }

    private var nowDateLabel: String {
        let date = Date(timeIntervalSince1970: TimeInterval(cachedNow?.computed_at ?? Int(Date().timeIntervalSince1970)))
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.dateFormat = "EEEE, MMM d"
        if let timezone = cachedNow?.timezone,
           let displayZone = TimeZone(identifier: timezone) {
            formatter.timeZone = displayZone
        }
        return formatter.string(from: date)
    }

    private var nowLocationLabel: String {
        if let location = calendarItems.first?.location?.trimmingCharacters(in: .whitespacesAndNewlines),
           !location.isEmpty {
            return location
        }
        if let timezone = cachedNow?.timezone,
           let city = timezone.split(separator: "/").last {
            return String(city).replacingOccurrences(of: "_", with: " ")
        }
        return "Local"
    }

    private var nowDeviceLabel: String {
        store.effectiveAuthorityLabel
            ?? cachedNow?.mesh_summary?.authority_label
            ?? "iPhone"
    }

    private func formatCalendarTime(_ timestamp: Int) -> String {
        let date = Date(timeIntervalSince1970: TimeInterval(timestamp))
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.timeStyle = .short
        if let timezone = cachedNow?.timezone,
           let displayZone = TimeZone(identifier: timezone) {
            formatter.timeZone = displayZone
        }
        return formatter.string(from: date)
    }

    private func calendarTitleWithTime(_ event: NowEventData, emphasis: String?) -> some View {
        HStack(spacing: 4) {
            if let emphasis {
                Text("\(emphasis):")
                    .font(.caption2.weight(.semibold))
                    .foregroundStyle(.secondary)
            }
            Text(event.title)
                .lineLimit(1)
        }
    }

    @ViewBuilder
    private var calendarSection: some View {
        VStack(alignment: .leading, spacing: 10) {
            collapsiblePanelHeader(
                "CALENDAR",
                count: calendarItems.count,
                icon: "calendar",
                tint: .secondary,
                isExpanded: calendarExpanded
            ) {
                withAnimation(.spring(response: 0.24, dampingFraction: 0.86)) {
                    calendarExpanded.toggle()
                }
            }

            if calendarExpanded {
                if let emptyMessage = cachedNow?.schedule.empty_message,
                   calendarItems.isEmpty {
                    Text(emptyMessage)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                } else if calendarItems.isEmpty {
                    Text("No calendar events are currently staged.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                } else {
                    VStack(alignment: .leading, spacing: 8) {
                        ForEach(Array(calendarItems.enumerated()), id: \.offset) { index, event in
                            calendarRow(event, emphasis: index == 0 && !calendarEventIsCompleted(event) ? "Next" : nil)
                        }
                    }
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    @ViewBuilder
    private var nudgeSection: some View {
        if !visibleNudgeBars.isEmpty {
            VStack(alignment: .leading, spacing: 8) {
                collapsiblePanelHeader(
                    "NUDGES",
                    count: visibleNudgeBars.count,
                    icon: "exclamationmark.triangle",
                    tint: .secondary,
                    isExpanded: nudgesExpanded
                ) {
                    withAnimation(.spring(response: 0.24, dampingFraction: 0.86)) {
                        nudgesExpanded.toggle()
                    }
                }

                if nudgesExpanded {
                    VStack(alignment: .leading, spacing: 8) {
                        ForEach(visibleNudgeBars) { bar in
                            compactNowBar(bar)
                        }
                    }
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    @ViewBuilder
    private var activeTaskSection: some View {
        VStack(alignment: .leading, spacing: 8) {
            collapsiblePanelHeader(
                activeLaneItems.count == 1 ? "ACTIVE TASK" : "ACTIVE TASKS",
                count: activeLaneItems.count,
                icon: "sparkles",
                tint: .orange,
                isExpanded: activeExpanded
            ) {
                withAnimation(.spring(response: 0.24, dampingFraction: 0.86)) {
                    activeExpanded.toggle()
                }
            }

            if activeExpanded {
                if !activeLaneItems.isEmpty {
                    taskLaneRows(activeLaneItems, emphasis: .active)
                }
            }
        }
        .padding(.top, 4)
    }

    @ViewBuilder
    private var nextUpSection: some View {
        VStack(alignment: .leading, spacing: 10) {
            collapsiblePanelHeader(
                "NEXT UP",
                count: nextUpLaneItems.count,
                icon: "calendar",
                tint: .secondary,
                isExpanded: nextUpExpanded
            ) {
                withAnimation(.spring(response: 0.24, dampingFraction: 0.86)) {
                    nextUpExpanded.toggle()
                }
            }

            if nextUpExpanded {
                if nextUpLaneItems.isEmpty {
                    Text("No next item is staged right now.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                } else {
                    taskLaneRows(nextUpLaneItems, emphasis: .pending)
                }
            }
        }
    }

    private var agentInboxSection: some View {
        VStack(alignment: .leading, spacing: 8) {
            collapsiblePanelHeader(
                "AGENT INBOX",
                count: agentInbox.items.count,
                icon: "tray.full",
                tint: .secondary,
                isExpanded: agentInboxExpanded
            ) {
                agentInboxExpanded.toggle()
            }

            if agentInboxExpanded {
                Text(agentInbox.origin.label)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                if agentInbox.items.isEmpty {
                    Text(agentInbox.emptyLabel)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
                ForEach(agentInbox.items) { item in
                    agentInboxRow(item)
                    if selectedAgentActionID == item.id {
                        agentInboxDetail(item)
                    }
                }
            }
        }
        .onChange(of: agentInbox.items.map(\.id)) { ids in
            if let selectedAgentActionID, !ids.contains(selectedAgentActionID) {
                self.selectedAgentActionID = nil
            }
        }
    }

    private func agentInboxRow(_ item: ActionItemData) -> some View {
        Button {
            selectedAgentActionID = selectedAgentActionID == item.id ? nil : item.id
        } label: {
            HStack(alignment: .top, spacing: 8) {
                Image(systemName: item.inboxSymbol)
                    .foregroundStyle(agentInboxTint(item.inboxTone))
                    .accessibilityHidden(true)
                VStack(alignment: .leading, spacing: 3) {
                    Text(item.title)
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(.primary)
                    Text("\(item.inboxKindLabel) · \(item.inboxStateLabel)")
                        .font(.caption)
                        .foregroundStyle(agentInboxTint(item.inboxTone))
                    Text(agentInboxProject(item) ?? "No project reference")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    Text(item.inboxAge() ?? "Age unavailable")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
                Spacer(minLength: 8)
                Image(systemName: selectedAgentActionID == item.id ? "chevron.down" : "chevron.right")
                    .foregroundStyle(.secondary)
                    .accessibilityHidden(true)
            }
            .frame(maxWidth: .infinity, minHeight: AppleUILayout.minimumTouchTarget, alignment: .leading)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(selectedAgentActionID == item.id ? .isSelected : [])
        .accessibilityHint("Shows reported action details. Does not approve or execute.")
    }

    private func agentInboxDetail(_ item: ActionItemData) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            Divider()
            Text(item.title).font(.headline)
            Label(item.inboxKindLabel + " · " + item.inboxStateLabel, systemImage: item.inboxSymbol)
                .foregroundStyle(agentInboxTint(item.inboxTone))
                .font(.caption)
            Text(item.summary)
            if let project = agentInboxProject(item) {
                Label(project, systemImage: "folder")
            }
            Text(item.inboxAge() ?? "Age unavailable")
                .font(.caption)
                .foregroundStyle(.secondary)
            if let snoozedUntil = item.snoozed_until {
                Text("Backend snooze until \(snoozedUntil)")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            if !item.evidence.isEmpty {
                Text("Reported evidence").font(.headline)
                ForEach(Array(item.evidence.enumerated()), id: \.offset) { entry in
                    VStack(alignment: .leading, spacing: 3) {
                        Text(entry.element.label)
                        Text(entry.element.source_kind).font(.caption).foregroundStyle(.secondary)
                        if let detail = entry.element.detail {
                            Text(detail).font(.caption)
                        }
                    }
                }
            }
            Text("Read-only action details. No response or approval route is connected here.")
                .font(.caption)
                .foregroundStyle(.secondary)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func agentInboxProject(_ item: ActionItemData) -> String? {
        guard let id = item.project_id else { return nil }
        return store.projects.first(where: { $0.id == id })?.name ?? "Project reference unavailable"
    }

    private func agentInboxTint(_ tone: InboxSemanticTone) -> Color {
        switch tone {
        case .neutral: return .secondary
        case .attention: return .orange
        case .blocked: return .red
        case .review: return .accentColor
        }
    }

    @ViewBuilder
    private var inboxSection: some View {
        VStack(alignment: .leading, spacing: 8) {
            collapsiblePanelHeader(
                "INBOX",
                count: inboxLaneItems.count,
                icon: "tray",
                tint: .secondary,
                isExpanded: inboxExpanded
            ) {
                withAnimation(.spring(response: 0.24, dampingFraction: 0.86)) {
                    inboxExpanded.toggle()
                }
            }

            if inboxLaneItems.isEmpty {
                Text("No Inbox tasks are waiting right now.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            } else if inboxExpanded {
                taskLaneRows(inboxLaneItems, emphasis: .inbox)
            }
        }
    }

    @ViewBuilder
    private var backlogSection: some View {
        if !laterLaneItems.isEmpty {
            VStack(alignment: .leading, spacing: 8) {
                collapsiblePanelHeader(
                    "BACKLOG",
                    count: laterLaneItems.count,
                    icon: "clock",
                    tint: .secondary,
                    isExpanded: backlogExpanded
                ) {
                    withAnimation(.spring(response: 0.24, dampingFraction: 0.86)) {
                        backlogExpanded.toggle()
                    }
                }

                if backlogExpanded {
                    VStack(alignment: .leading, spacing: 8) {
                        Text("Tasks outside today's due context stay here until you pull them into the day.")
                            .font(.caption)
                            .foregroundStyle(.secondary)
                        taskLaneRows(laterLaneItems, emphasis: .later)
                    }
                }
            }
        }
    }

    @ViewBuilder
    private var completedSection: some View {
        if !completedLaneItems.isEmpty {
            VStack(alignment: .leading, spacing: 8) {
                collapsiblePanelHeader(
                    "COMPLETED",
                    count: completedLaneItems.count,
                    icon: "checkmark.circle",
                    tint: .secondary,
                    isExpanded: completedExpanded
                ) {
                    withAnimation(.spring(response: 0.24, dampingFraction: 0.86)) {
                        completedExpanded.toggle()
                    }
                }

                if completedExpanded {
                    taskLaneRows(completedLaneItems, emphasis: .completed)
                }
            }
        }
    }

    @ViewBuilder
    private var taskCompletionProgress: some View {
        VStack(alignment: .leading, spacing: 4) {
            HStack {
                Text("TASK COMPLETION")
                Spacer()
                Text(taskProgressLabel)
            }
            .font(.caption2)
            .foregroundStyle(.secondary)

            GeometryReader { proxy in
                ZStack(alignment: .leading) {
                    Capsule()
                        .fill(Color.primary.opacity(0.08))
                    Capsule()
                        .fill(Color.orange)
                        .frame(width: proxy.size.width * laneCompletedRatio)
                    if laneOverflowRatio > 0 {
                        Capsule()
                            .fill(Color.orange.opacity(0.38))
                            .frame(width: min(max(3, proxy.size.width * laneOverflowRatio), max(0, proxy.size.width * (1 - laneCompletedRatio))))
                            .offset(x: proxy.size.width * laneCompletedRatio)
                    }
                }
                .clipShape(Capsule())
            }
            .frame(height: 6)
        }
    }

    @ViewBuilder
    private func taskLaneRows(_ items: [NowTaskLaneItemData], emphasis: LaneItemEmphasis) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            ForEach(items) { item in
                laneItemRow(item, emphasis: emphasis)
                    .opacity(fadingCompletedTaskIDs.contains(item.id) ? 0 : 1)
                    .scaleEffect(fadingCompletedTaskIDs.contains(item.id) ? 0.985 : 1)
                    .animation(.easeInOut(duration: 0.42), value: fadingCompletedTaskIDs)
            }
        }
    }

    @ViewBuilder
    private func collapsiblePanelHeader(
        _ title: String,
        count: Int?,
        icon: String = "checklist",
        tint: Color = .secondary,
        isExpanded: Bool,
        action: @escaping () -> Void
    ) -> some View {
        Button(action: action) {
            HStack(spacing: 6) {
                Image(systemName: icon)
                    .font(.footnote)
                    .foregroundStyle(tint)
                Text(count.map { "\(title) (\($0))" } ?? title)
                    .lineLimit(1)
                    .minimumScaleFactor(0.86)
                Spacer(minLength: 8)
                Rectangle()
                    .fill(Color.primary.opacity(0.12))
                    .frame(height: 1)
                Image(systemName: isExpanded ? "chevron.down" : "chevron.right")
                    .font(.footnote.weight(.semibold))
                    .foregroundStyle(.tertiary)
                    .frame(width: 18, height: 18)
            }
            .frame(minHeight: AppleUILayout.compactControlHeight, alignment: .center)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .font(.footnote.weight(.semibold))
        .foregroundStyle(tint)
        .accessibilityLabel("\(title)\(count.map { " \($0)" } ?? "")")
        .accessibilityValue(isExpanded ? "Expanded" : "Collapsed")
        .accessibilityHint(isExpanded ? "Double tap to collapse." : "Double tap to expand.")
    }

    private func handleNudgeAction(bar: NowNudgeBarData, action: NowNudgeActionData) {
        if action.kind.starts(with: "jump_backlog") {
            backlogExpanded = true
            return
        }
        if action.kind == "open_thread", bar.primary_thread_id?.isEmpty == false {
            onOpenThreads()
            return
        }
        if action.kind.starts(with: "reschedule_today") {
            let ids = parseNudgeCommitmentIDs(from: action.kind)
            Task { await store.rescheduleNowTasksToToday(commitmentIDs: ids) }
        }
    }

    private func parseNudgeCommitmentIDs(from actionKind: String) -> [String] {
        guard let separatorIndex = actionKind.firstIndex(of: ":") else { return [] }
        let suffix = actionKind[actionKind.index(after: separatorIndex)...]
        return suffix
            .split(separator: ",")
            .map { String($0).trimmingCharacters(in: .whitespacesAndNewlines) }
            .filter { !$0.isEmpty }
    }

    private enum LaneItemEmphasis {
        case active
        case pending
        case inbox
        case later
        case completed
    }

    @ViewBuilder
    private func laneItemRow(_ item: NowTaskLaneItemData, emphasis: LaneItemEmphasis) -> some View {
        HStack(alignment: .center, spacing: 8) {
            laneItemLeadingControl(item, emphasis: emphasis)

            VStack(alignment: .leading, spacing: 6) {
                HStack(alignment: .top, spacing: 8) {
                    Text(laneItemTitle(item))
                        .font(.body)
                        .strikethrough(laneItemVisuallyCompleted(item, emphasis: emphasis), color: .secondary)
                        .lineLimit(2)
                        .fixedSize(horizontal: false, vertical: true)

                    Spacer(minLength: 8)

                    laneItemTopBadges(item)
                }

                if let description = item.description, !description.isEmpty {
                    Text(description)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .lineLimit(2)
                }

                laneItemMetadataRow(item)
            }
            .frame(maxWidth: .infinity, alignment: .leading)

            Spacer(minLength: 8)

            if item.primary_thread_id?.isEmpty == false {
                Button {
                    onOpenThreads()
                } label: {
                    Image(systemName: "bubble.left")
                        .font(.title3)
                        .frame(width: AppleUILayout.minimumTouchTarget, height: AppleUILayout.minimumTouchTarget)
                }
                .buttonStyle(.borderless)
                .foregroundStyle(.secondary)
                .accessibilityLabel("Open thread for \(laneItemTitle(item))")
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.horizontal, 8)
        .padding(.vertical, 6)
        .background {
            laneItemBackground(emphasis)
        }
        .overlay {
            laneItemBorder(emphasis)
        }
        .accessibilityElement(children: .contain)
        .contextMenu {
            if item.task_kind == .commitment {
                Button("Move to active task") {
                    Task { await store.updateNowTaskLane(commitmentID: item.id, lane: "active") }
                }
                Button("Move to next up") {
                    Task { await store.updateNowTaskLane(commitmentID: item.id, lane: "next_up") }
                }
                Button("Move to backlog") {
                    Task { await store.updateNowTaskLane(commitmentID: item.id, lane: "if_time_allows") }
                }
                Button {
                    Task {
                        await store.updateNowTaskDue(
                            commitmentID: item.id,
                            dueAt: laneItemTomorrowDueDate()
                        )
                    }
                } label: {
                    Label("Bump to tomorrow", systemImage: "calendar.badge.clock")
                }
                Button {
                    Task {
                        await store.updateNowTaskDue(commitmentID: item.id, dueAt: nil)
                    }
                } label: {
                    Label("Unschedule", systemImage: "calendar.badge.minus")
                }
                Button(laneItemIsCompleted(item) ? "Reopen" : "Complete") {
                    Task { await toggleLaneItemCompletion(item) }
                }
                Button {
                    taskEditorSheet = .edit(item)
                } label: {
                    Label("Edit task", systemImage: "pencil")
                }
            }
        }
    }

    @ViewBuilder
    private func laneItemTopBadges(_ item: NowTaskLaneItemData) -> some View {
        let priority = laneItemPriorityLabel(item)
        let due = laneItemDueLabel(item)
        if priority != nil || due != nil {
            HStack(spacing: 5) {
                if let priority {
                    laneItemPriorityBadge(priority)
                }
                if let due {
                    laneItemDueBadge(item, label: due)
                }
            }
            .fixedSize(horizontal: true, vertical: false)
        }
    }

    @ViewBuilder
    private func laneItemDueBadge(_ item: NowTaskLaneItemData, label: String) -> some View {
        if laneItemIsOverdue(item) {
            Label("\(laneItemOverdueDays(item))d", systemImage: "clock")
                .labelStyle(.titleAndIcon)
                .font(.caption2.weight(.bold))
                .lineLimit(1)
                .foregroundStyle(.red)
                .accessibilityLabel("Overdue by \(laneItemOverdueDays(item)) days")
        } else {
            Text(label)
                .font(.caption2.weight(.semibold))
                .lineLimit(1)
                .foregroundStyle(laneItemDueColor(item))
                .padding(.horizontal, 7)
                .padding(.vertical, 3)
                .background(laneItemDueColor(item).opacity(0.10), in: Capsule())
                .overlay(Capsule().stroke(laneItemDueColor(item).opacity(0.18), lineWidth: 1))
                .accessibilityLabel("Due \(label)")
        }
    }

    @ViewBuilder
    private func laneItemMetadataRow(_ item: NowTaskLaneItemData) -> some View {
        let project = laneItemProjectLabel(item)
        let metadata = laneItemMetadata(item)
        if project != nil || !metadata.isEmpty {
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 6) {
                    if let project {
                        laneItemProjectChip(project)
                    }
                    ForEach(metadata, id: \.self) { value in
                        Text(value)
                            .font(.caption2.weight(.medium))
                            .lineLimit(1)
                            .foregroundStyle(.secondary)
                            .padding(.horizontal, 6)
                            .padding(.vertical, 2)
                            .background(Color.primary.opacity(0.055), in: Capsule())
                    }
                }
                .fixedSize(horizontal: true, vertical: false)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    private func laneItemProjectChip(_ project: String) -> some View {
        let tint = laneItemProjectColor(project)
        return Text(project)
            .font(.caption2.weight(.semibold))
            .lineLimit(1)
            .foregroundStyle(tint)
            .padding(.horizontal, 6)
            .padding(.vertical, 2)
            .background(tint.opacity(0.12), in: Capsule())
            .overlay(Capsule().stroke(tint.opacity(0.22), lineWidth: 1))
    }

    private func laneItemTitle(_ item: NowTaskLaneItemData) -> String {
        if let title = item.title, !title.isEmpty {
            return title
        }
        return item.text
    }

    private func laneItemProjectLabel(_ item: NowTaskLaneItemData) -> String? {
        let project = item.project?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        return project.isEmpty ? nil : project
    }

    private func laneItemMetadata(_ item: NowTaskLaneItemData) -> [String] {
        var values: [String] = []
        let project = laneItemProjectLabel(item)
        func append(_ value: String?) {
            let trimmed = value?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
            guard !trimmed.isEmpty, !laneItemLooksLikeTimestamp(trimmed) else { return }
            guard !laneItemLooksLikePriorityTag(trimmed) else { return }
            if let project, project.caseInsensitiveCompare(trimmed) == .orderedSame {
                return
            }
            if !values.contains(where: { $0.caseInsensitiveCompare(trimmed) == .orderedSame }) {
                values.append(trimmed)
            }
        }

        for tag in item.tags ?? [] where !tag.isEmpty && values.count < 6 {
            append(tag)
        }
        return values
    }

    private func laneItemPriorityLabel(_ item: NowTaskLaneItemData) -> String? {
        (item.tags ?? [])
            .map { $0.trimmingCharacters(in: .whitespacesAndNewlines).uppercased() }
            .first(where: laneItemLooksLikePriorityTag)
    }

    private func laneItemPriorityBadge(_ priority: String) -> some View {
        let tint = laneItemPriorityColor(priority)
        return Text(priority)
            .font(.caption2.weight(.bold))
            .lineLimit(1)
            .foregroundStyle(tint)
            .padding(.horizontal, 6)
            .padding(.vertical, 3)
            .background(tint.opacity(0.12), in: Capsule())
            .overlay(Capsule().stroke(tint.opacity(0.24), lineWidth: 1))
            .accessibilityLabel("Priority \(priority)")
    }

    private func laneItemPriorityColor(_ priority: String) -> Color {
        switch priority.uppercased() {
        case "P1":
            return .red
        case "P2":
            return .orange
        case "P3":
            return .blue
        default:
            return .secondary
        }
    }

    private func laneItemDueLabel(_ item: NowTaskLaneItemData) -> String? {
        if laneItemIsOverdue(item) {
            return "Overdue"
        }
        let dueLabel = item.due_label?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        if !dueLabel.isEmpty, !laneItemLooksLikeTimestamp(dueLabel) {
            return dueLabel
        }
        let deadlineLabel = item.deadline_label?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        if !deadlineLabel.isEmpty, !laneItemLooksLikeTimestamp(deadlineLabel) {
            return deadlineLabel
        }
        return laneItemDateLabel(item.due_at)
    }

    private func laneItemIsOverdue(_ item: NowTaskLaneItemData) -> Bool {
        item.is_overdue == true
            || item.deadline_passed == true
            || item.due_label?.localizedCaseInsensitiveContains("overdue") == true
            || item.deadline_label?.localizedCaseInsensitiveContains("overdue") == true
    }

    private func laneItemOverdueDays(_ item: NowTaskLaneItemData) -> Int {
        let candidates = [item.due_at, item.deadline]
        let formatter = ISO8601DateFormatter()
        let now = Date()
        let calendar = Calendar.current

        for value in candidates {
            guard let value,
                  let date = formatter.date(from: value)
            else {
                continue
            }
            let start = calendar.startOfDay(for: date)
            let end = calendar.startOfDay(for: now)
            return max(0, calendar.dateComponents([.day], from: start, to: end).day ?? 0)
        }

        return 0
    }

    private func laneItemDueColor(_ item: NowTaskLaneItemData) -> Color {
        if laneItemIsOverdue(item) {
            return .red
        }
        return .secondary
    }

    private func laneItemTomorrowDueDate() -> Date {
        let calendar = Calendar.current
        let tomorrowStart = calendar.startOfDay(
            for: calendar.date(byAdding: .day, value: 1, to: Date()) ?? Date().addingTimeInterval(86_400)
        )
        let nextDayStart = calendar.date(byAdding: .day, value: 1, to: tomorrowStart)
            ?? tomorrowStart.addingTimeInterval(86_400)
        return nextDayStart.addingTimeInterval(-1)
    }

    private func laneItemProjectColor(_ project: String) -> Color {
        let palette: [Color] = [.blue, .green, .purple, .pink, .teal, .indigo, .cyan]
        let scalarSum = project.unicodeScalars.reduce(0) { $0 + Int($1.value) }
        return palette[scalarSum % palette.count]
    }

    private func laneItemLooksLikeTimestamp(_ value: String) -> Bool {
        value.contains("T") && value.contains(":") && (value.hasSuffix("Z") || value.contains("+"))
    }

    private func laneItemLooksLikePriorityTag(_ value: String) -> Bool {
        matchesPriorityTag(value.trimmingCharacters(in: .whitespacesAndNewlines).uppercased())
    }

    private func matchesPriorityTag(_ value: String) -> Bool {
        value == "P1" || value == "P2" || value == "P3" || value == "P4"
    }

    private func laneItemDateLabel(_ value: String?) -> String? {
        guard let value, !value.isEmpty else { return nil }
        let formatter = ISO8601DateFormatter()
        guard let date = formatter.date(from: value) else { return nil }
        let display = DateFormatter()
        display.dateFormat = "MMM d"
        return display.string(from: date)
    }

    private func laneItemIsCompleted(_ item: NowTaskLaneItemData) -> Bool {
        item.state == "completed" || item.state == "done"
    }

    private func openLaneItems(_ items: [NowTaskLaneItemData]) -> [NowTaskLaneItemData] {
        items.filter { !locallyCompletedTaskIDs.contains($0.id) }
    }

    private func openLaneIDs(in taskLane: NowTaskLaneData?) -> Set<String> {
        guard let taskLane else { return [] }
        var ids = Set<String>()
        if let activeItems = taskLane.active_items {
            ids.formUnion(activeItems.map(\.id))
        }
        if let active = taskLane.active {
            ids.insert(active.id)
        }
        ids.formUnion((taskLane.next_up ?? taskLane.pending).map(\.id))
        ids.formUnion((taskLane.inbox ?? []).map(\.id))
        ids.formUnion((taskLane.if_time_allows ?? []).map(\.id))
        return ids
    }

    private func completedLaneIDs(in taskLane: NowTaskLaneData?) -> Set<String> {
        guard let taskLane else { return [] }
        return Set((taskLane.completed ?? taskLane.recent_completed).map(\.id))
    }

    private func reconcileLocalCompletionState(with taskLane: NowTaskLaneData?) {
        guard !locallyCompletedTaskIDs.isEmpty else { return }
        let completedIDs = completedLaneIDs(in: taskLane)
        let remainingIDs = locallyCompletedTaskIDs.filter { id in
            !completedIDs.contains(id)
        }
        locallyCompletedTaskItems = locallyCompletedTaskItems.filter { id, _ in
            remainingIDs.contains(id)
        }
        locallyCompletedTaskOrder.removeAll { id in
            !remainingIDs.contains(id)
        }
    }

    @ViewBuilder
    private func laneItemLeadingControl(_ item: NowTaskLaneItemData, emphasis: LaneItemEmphasis) -> some View {
        if laneItemCanToggleCompletion(item) {
            let isCompleted = laneItemVisuallyCompleted(item, emphasis: emphasis)
            let isPending = pendingTaskCompletionIDs.contains(item.id)
            let isOptimistic = optimisticCompletedTaskIDs.contains(item.id)

            Button {
                Task { await toggleLaneItemCompletion(item) }
            } label: {
                ZStack {
                    RoundedRectangle(cornerRadius: 8, style: .continuous)
                        .fill(isCompleted ? laneItemCheckboxTint(emphasis).opacity(0.22) : Color.clear)
                        .frame(width: 32, height: 32)
                        .overlay {
                            RoundedRectangle(cornerRadius: 8, style: .continuous)
                                .stroke(
                                    isCompleted ? laneItemCheckboxTint(emphasis).opacity(0.82) : Color.secondary.opacity(0.55),
                                    lineWidth: 2
                                )
                        }

                    if isPending && !isOptimistic {
                        ProgressView()
                            .controlSize(.mini)
                            .tint(.orange)
                    } else if isCompleted {
                        Image(systemName: "checkmark")
                            .font(.system(size: 15, weight: .bold))
                            .foregroundStyle(laneItemCheckboxTint(emphasis))
                    }
                }
                .frame(width: AppleUILayout.minimumTouchTarget, height: AppleUILayout.minimumTouchTarget)
                .contentShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
            }
            .buttonStyle(.plain)
            .disabled(isPending || isOptimistic)
            .accessibilityLabel((isCompleted ? "Reopen " : "Complete ") + laneItemTitle(item))
            .accessibilityValue(isPending ? "Updating" : (isCompleted ? "Completed" : "Incomplete"))
        } else {
            Image(systemName: "calendar")
                .font(.title3)
                .foregroundStyle(laneItemColor(emphasis))
                .frame(width: AppleUILayout.minimumTouchTarget, height: AppleUILayout.minimumTouchTarget)
        }
    }

    private func laneItemColor(_ emphasis: LaneItemEmphasis) -> Color {
        emphasis == .active ? .orange : .secondary
    }

    private func laneItemCheckboxTint(_ emphasis: LaneItemEmphasis) -> Color {
        switch emphasis {
        case .active:
            return .orange
        case .completed:
            return .green
        case .pending, .inbox, .later:
            return .secondary
        }
    }

    private func laneItemCanToggleCompletion(_ item: NowTaskLaneItemData) -> Bool {
        item.task_kind == .commitment || item.task_kind == .task
    }

    private func laneItemVisuallyCompleted(_ item: NowTaskLaneItemData, emphasis: LaneItemEmphasis) -> Bool {
        laneItemIsCompleted(item)
            || emphasis == .completed
            || optimisticCompletedTaskIDs.contains(item.id)
    }

    private func toggleLaneItemCompletion(_ item: NowTaskLaneItemData) async {
        guard laneItemCanToggleCompletion(item) else { return }
        guard !pendingTaskCompletionIDs.contains(item.id) else { return }
        pendingTaskCompletionIDs.insert(item.id)

        if laneItemIsCompleted(item) || locallyCompletedTaskIDs.contains(item.id) {
            locallyCompletedTaskItems[item.id] = nil
            locallyCompletedTaskOrder.removeAll { $0 == item.id }
            defer { pendingTaskCompletionIDs.remove(item.id) }
            await store.updateNowTaskLane(commitmentID: item.id, lane: "next_up")
            return
        }

        optimisticCompletedTaskIDs.insert(item.id)
        try? await Task.sleep(nanoseconds: 1_450_000_000)
        let _: Void = withAnimation(.easeInOut(duration: 0.42)) {
            fadingCompletedTaskIDs.insert(item.id)
        }
        try? await Task.sleep(nanoseconds: 520_000_000)
        locallyCompletedTaskItems[item.id] = item
        if !locallyCompletedTaskOrder.contains(item.id) {
            locallyCompletedTaskOrder.insert(item.id, at: 0)
        }
        withAnimation(.easeInOut(duration: 0.2)) {
            completedExpanded = true
        }
        let didUpdate = await store.updateNowTaskLane(commitmentID: item.id, lane: "completed")
        if !didUpdate {
            locallyCompletedTaskItems[item.id] = nil
            locallyCompletedTaskOrder.removeAll { $0 == item.id }
        }
        pendingTaskCompletionIDs.remove(item.id)
        optimisticCompletedTaskIDs.remove(item.id)
        fadingCompletedTaskIDs.remove(item.id)
        reconcileLocalCompletionState(with: store.now?.task_lane)
    }

    @ViewBuilder
    private func laneItemBackground(_ emphasis: LaneItemEmphasis) -> some View {
        if emphasis == .active {
            ActiveTaskPillBackground()
        } else {
            RoundedRectangle(cornerRadius: 14, style: .continuous)
                .fill(Color(uiColor: .tertiarySystemGroupedBackground))
        }
    }

    @ViewBuilder
    private func laneItemBorder(_ emphasis: LaneItemEmphasis) -> some View {
        RoundedRectangle(cornerRadius: 14, style: .continuous)
            .stroke(
                emphasis == .active ? Color.orange.opacity(0.28) : Color.primary.opacity(0.05),
                lineWidth: 1
            )
    }

    @ViewBuilder
    private func commitmentRow(_ item: NowTaskData, prominent: Bool) -> some View {
        HStack(alignment: .top, spacing: 10) {
            Image(systemName: item.commitment_kind == nil ? "tray" : "checklist")
                .foregroundStyle(prominent ? Color.orange : .secondary)
                .padding(.top, 2)

            VStack(alignment: .leading, spacing: 4) {
                Text(item.text)
                    .font(prominent ? .headline : .body)

                HStack(spacing: 8) {
                    Text(item.source_type.replacingOccurrences(of: "_", with: " ").capitalized)
                    if let project = item.project, !project.isEmpty {
                        Text(project)
                    }
                    if let dueAt = laneItemDateLabel(item.due_at) {
                        Text(dueAt)
                    }
                }
                .font(.caption)
                .foregroundStyle(.secondary)
            }

            Spacer(minLength: 8)

            if item.commitment_kind != nil {
                Button {
                    Task { await store.markCommitmentDone(id: item.id) }
                } label: {
                    Image(systemName: "checkmark.circle")
                }
                .buttonStyle(.borderless)
                .foregroundStyle(.orange)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(10)
        .background(
            prominent ? Color.orange.opacity(0.10) : Color(uiColor: .tertiarySystemGroupedBackground),
            in: RoundedRectangle(cornerRadius: 12, style: .continuous)
        )
    }

    @ViewBuilder
    private func calendarRow(_ event: NowEventData, emphasis: String?) -> some View {
        let isCompleted = calendarEventIsCompleted(event)
        HStack(alignment: .center, spacing: 8) {
            ZStack {
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .stroke(Color.secondary.opacity(0.55), lineWidth: 2)
                    .frame(width: 32, height: 32)
                Image(systemName: "calendar")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(.secondary)
            }
            .frame(width: AppleUILayout.minimumTouchTarget, height: AppleUILayout.minimumTouchTarget)

            VStack(alignment: .leading, spacing: 6) {
                HStack(alignment: .top, spacing: 8) {
                    calendarTitleWithTime(event, emphasis: emphasis)
                        .font(.body.weight(.semibold))
                        .foregroundStyle(isCompleted ? .secondary : .primary)
                        .strikethrough(isCompleted, color: .secondary)
                        .lineLimit(2)

                    Spacer(minLength: 8)

                    Text(calendarEventTimeRange(event))
                        .font(.caption2.weight(.semibold))
                        .foregroundStyle(.secondary)
                        .padding(.horizontal, 7)
                        .padding(.vertical, 3)
                        .background(Color.secondary.opacity(0.10), in: Capsule())
                        .overlay(Capsule().stroke(Color.secondary.opacity(0.18), lineWidth: 1))
                }

                if let location = event.location, !location.isEmpty {
                    Text(location)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .strikethrough(isCompleted, color: .secondary)
                }

                HStack(spacing: 6) {
                    if isCompleted {
                        Text("Done")
                    }
                    if let leaveBy = event.leave_by_ts, !isCompleted {
                        Text("Leave by \(formatUnix(leaveBy))")
                    }
                    if let prep = event.prep_minutes {
                        Text("Prep \(prep)m")
                    }
                    if let travel = event.travel_minutes {
                        Text("Travel \(travel)m")
                    }
                }
                .font(.caption2.weight(.medium))
                .foregroundStyle(.tertiary)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.horizontal, 8)
        .padding(.vertical, 6)
        .background(Color(uiColor: .tertiarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 14, style: .continuous))
        .overlay {
            RoundedRectangle(cornerRadius: 14, style: .continuous)
                .stroke(Color.primary.opacity(0.045), lineWidth: 1)
        }
    }

    private func calendarEventIsCompleted(_ event: NowEventData) -> Bool {
        let timestamp = event.end_ts ?? event.start_ts
        return timestamp < Int(Date().timeIntervalSince1970)
    }

    private func calendarEventTimeRange(_ event: NowEventData) -> String {
        if let end = event.end_ts {
            return "\(formatCalendarTime(event.start_ts)) - \(formatCalendarTime(end))"
        }
        return formatCalendarTime(event.start_ts)
    }

    @ViewBuilder
    private func compactNowBar(_ bar: NowNudgeBarData) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack(alignment: .top) {
                VStack(alignment: .leading, spacing: 3) {
                    Text(bar.title)
                        .font(.callout.weight(.semibold))
                        .lineLimit(1)
                    Text(bar.summary)
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                        .lineLimit(1)
                }
                Spacer()
                Image(systemName: nowBarKindIcon(bar.kind))
                    .font(.caption2)
                    .foregroundStyle(bar.urgent ? Color.orange : .secondary)
                    .frame(width: 24, height: 24)
                    .background(
                        (bar.urgent ? Color.orange : Color.secondary).opacity(0.10),
                        in: Circle()
                    )
                    .accessibilityLabel(nowBarKindLabel(bar.kind))
            }

            if !bar.actions.isEmpty {
                Spacer(minLength: 4)

                ViewThatFits(in: .horizontal) {
                    HStack(spacing: 8) {
                        ForEach(bar.actions) { action in
                            nowBarActionButton(bar: bar, action: action)
                        }
                    }

                    VStack(alignment: .leading, spacing: 7) {
                        ForEach(bar.actions) { action in
                            nowBarActionButton(bar: bar, action: action)
                        }
                    }
                }
                .frame(maxWidth: .infinity, alignment: .trailing)
            }
        }
        .frame(maxWidth: .infinity, minHeight: 90, alignment: .topLeading)
        .padding(8)
        .background(
            bar.urgent ? Color.orange.opacity(0.10) : Color(uiColor: .tertiarySystemGroupedBackground),
            in: RoundedRectangle(cornerRadius: 10, style: .continuous)
        )
    }

    private func nowBarActionButton(bar: NowNudgeBarData, action: NowNudgeActionData) -> some View {
        Button {
            handleNudgeAction(bar: bar, action: action)
        } label: {
            Label(action.label, systemImage: nowBarActionIcon(action.kind))
                .labelStyle(.titleAndIcon)
                .font(.footnote.weight(.semibold))
                .lineLimit(1)
                .minimumScaleFactor(0.82)
        }
        .buttonStyle(.borderless)
        .padding(.horizontal, 9)
        .frame(minHeight: AppleUILayout.compactControlHeight)
        .foregroundStyle(nowBarActionColor(action.kind))
        .background(
            Color(uiColor: .secondarySystemGroupedBackground),
            in: RoundedRectangle(cornerRadius: 14, style: .continuous)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 14, style: .continuous)
                .stroke(nowBarActionColor(action.kind).opacity(0.26), lineWidth: 1)
        )
        .accessibilityLabel(action.label)
    }

    private func nowBarActionIcon(_ kind: String) -> String {
        if kind == "open_thread" {
            return "bubble.left"
        }
        if kind.starts(with: "reschedule_today") {
            return "calendar.badge.clock"
        }
        if kind.starts(with: "jump_backlog") {
            return "archivebox"
        }
        return "arrow.right"
    }

    private func nowBarActionColor(_: String) -> Color {
        .orange
    }

}

private struct ThreadsTab: View {
    static let selectedConversationDefaultsKey = "vel_ios_threads_selected_conversation_id"

    @ObservedObject var store: VelClientStore
    @ObservedObject var voiceModel: VoiceCaptureModel
    let onOpenCapture: () -> Void
    let onOpenVoice: () -> Void
    let onOpenSystem: () -> Void
    let onOpenLinking: () -> Void

    @State private var conversationID: String?
    @State private var routeTarget: String?
    @State private var lastStatus: String?
    @State private var conversationHistory: [ChatHistoryRow] = []
    @State private var conversations: [AppleConversationData] = []
    @State private var conversationMessages: [AppleMessageData] = []
    @State private var threadsLoading = false
    @State private var messagesLoading = false
    @State private var threadsError: String?
    @State private var searchText = ""
    @State private var conversationFilter: ThreadConversationFilter = .active
    @State private var contextDraft: ConversationViewContextDraft?
    @State private var contextText = ""
    @State private var contextStatus: String?
    @State private var contextSending = false
    @State private var contextRoute: ConversationViewContextRoute?
    @State private var observedThreadsRoute: ConversationViewContextRoute?
    @State private var contextGeneration = UUID()

    private var currentContextMatches: Bool {
        guard let draft = contextDraft, let selected = selectedConversation else { return false }
        return !threadsLoading && !messagesLoading && threadsError == nil &&
            contextRoute != nil && contextRoute == store.threadViewContextRoute &&
            contextRoute == observedThreadsRoute &&
            draft.matches(conversationID: selected.id, updatedAt: selected.updated_at)
    }


    private var recentSignals: [SignalData] {
        Array(store.signals.prefix(24))
    }

    private var filteredConversations: [AppleConversationData] {
        conversations.filter { conversation in
            conversationMatchesFilter(conversation) && conversationMatchesSearch(conversation)
        }
    }

    private var selectedConversation: AppleConversationData? {
        guard let conversationID else { return nil }
        return conversations.first(where: { $0.id == conversationID })
    }

    var body: some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 10) {
                threadStatusStrip
                threadWindowSection
                threadContinuitySection
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.horizontal, 12)
            .padding(.top, 8)
            .padding(.bottom, 180)
        }
        .modifier(TopAlignedScrollContent())
        .scrollDismissesKeyboardIfAvailable()
        .refreshable {
            await store.refresh()
            await store.refreshSignals()
            await refreshThreads()
        }
        .task {
            await refreshThreads()
        }
        .onChange(of: conversationFilter) { _ in
            reconcileSelectedConversation()
        }
        .onChange(of: searchText) { _ in
            reconcileSelectedConversation()
        }
    }

    @ViewBuilder
    private var threadStatusStrip: some View {
        HStack(spacing: 6) {
            threadMetricPill(
                icon: store.isReachable ? "checkmark.circle.fill" : "wifi.exclamationmark",
                text: store.isReachable ? "Live" : "Cached",
                tint: store.isReachable ? .green : .secondary
            )
            threadMetricPill(
                icon: "bubble.left.and.bubble.right",
                text: "\(conversations.count)",
                tint: .secondary
            )
            threadMetricPill(
                icon: "text.bubble",
                text: "\(conversationMessages.count)",
                tint: .secondary
            )
            if store.pendingActionCount > 0 {
                threadMetricPill(
                    icon: "tray.full",
                    text: "\(store.pendingActionCount)",
                    tint: .secondary
                )
            }
            Spacer(minLength: 0)
            if threadsLoading || messagesLoading {
                ProgressView()
                    .controlSize(.mini)
            }
        }
        .padding(.horizontal, 2)
    }

    @ViewBuilder
    private var threadWindowSection: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack(spacing: 8) {
                threadSectionLabel("Conversations", icon: "bubble.left.and.bubble.right")
                Spacer()
                if let routeTarget {
                    Text(routeTarget.uppercased())
                        .font(.caption2.weight(.semibold))
                        .foregroundStyle(.secondary)
                }
            }

            threadSearchField
            threadFilterControl

            VStack(alignment: .leading, spacing: 6) {
                if let lastStatus, !lastStatus.isEmpty {
                    statusCaption(lastStatus)
                }

                if threadsLoading && conversations.isEmpty {
                    ProgressView()
                } else if let threadsError, !threadsError.isEmpty, filteredConversations.isEmpty {
                    statusCaption(threadsError)
                } else if filteredConversations.isEmpty {
                    emptyThreadHint
                } else {
                    VStack(alignment: .leading, spacing: 8) {
                        ForEach(Array(filteredConversations.prefix(10))) { conversation in
                            conversationRow(conversation)
                        }
                    }
                }
            }

            Divider()
                .opacity(0.45)

            VStack(alignment: .leading, spacing: 8) {
                threadSectionLabel("Active thread", icon: "text.bubble")
                if let selectedConversation {
                    activeThreadSummary(selectedConversation)
                } else {
                    statusCaption("No active conversation")
                }

                messagePreview
                contextualThreadComposer
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(12)
        .background(
            RoundedRectangle(cornerRadius: 16, style: .continuous)
                .fill(Color(uiColor: .secondarySystemGroupedBackground).opacity(0.86))
        )
        .overlay(
            RoundedRectangle(cornerRadius: 16, style: .continuous)
                .stroke(Color.primary.opacity(0.055), lineWidth: 1)
        )
    }

    @ViewBuilder
    private func conversationRow(_ conversation: AppleConversationData) -> some View {
        Button {
            conversationID = conversation.id
            persistSelectedConversationID(conversation.id)
            Task { await loadMessages(for: conversation.id) }
        } label: {
            HStack(alignment: .center, spacing: 9) {
                RoundedRectangle(cornerRadius: 2, style: .continuous)
                    .fill(conversation.id == conversationID ? Color.orange : Color.primary.opacity(0.10))
                    .frame(width: 3, height: 34)
                VStack(alignment: .leading, spacing: 4) {
                    HStack(alignment: .firstTextBaseline) {
                        Text(threadTitle(conversation))
                            .font(.subheadline.weight(conversation.id == conversationID ? .semibold : .medium))
                            .foregroundStyle(.primary)
                            .lineLimit(1)
                        Spacer(minLength: 8)
                        HStack(spacing: 4) {
                            Text(relativeConversationTimestamp(conversation))
                            Text("\(conversation.message_count)")
                                .monospacedDigit()
                        }
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                    }
                    if let summary = conversationPreview(conversation) {
                        Text(summary)
                            .font(.caption)
                            .foregroundStyle(.secondary)
                            .lineLimit(2)
                    } else {
                        Text(conversation.kind.replacingOccurrences(of: "_", with: " ").capitalized)
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.horizontal, 10)
            .padding(.vertical, 8)
            .background(
                conversation.id == conversationID ? Color.orange.opacity(0.095) : Color(uiColor: .tertiarySystemGroupedBackground).opacity(0.74),
                in: RoundedRectangle(cornerRadius: 11, style: .continuous)
            )
        }
        .buttonStyle(.plain)
    }

    @ViewBuilder
    private var emptyThreadHint: some View {
        let hints = threadHints
        if hints.isEmpty {
            statusCaption("No conversations")
        } else {
            VStack(alignment: .leading, spacing: 8) {
                ForEach(hints.prefix(4), id: \.id) { hint in
                    Button {
                        useThreadHint(hint)
                    } label: {
                        HStack {
                            Text(hint.label)
                                .font(.caption.weight(.semibold))
                            Spacer()
                            Image(systemName: "arrow.right")
                                .font(.caption2)
                        }
                    }
                    .buttonStyle(.plain)
                    .foregroundStyle(.orange)
                }
            }
        }
    }

    private var threadSearchField: some View {
        HStack(spacing: 7) {
            Image(systemName: "magnifyingglass")
                .font(.caption.weight(.semibold))
                .foregroundStyle(.secondary)
            TextField("Search threads", text: $searchText)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
                .submitLabel(.search)
                .font(.callout)
            if !searchText.isEmpty {
                Button {
                    searchText = ""
                } label: {
                    Image(systemName: "xmark.circle.fill")
                        .foregroundStyle(.secondary)
                }
                .buttonStyle(.plain)
                .accessibilityLabel("Clear thread search")
            }
        }
        .padding(.horizontal, 10)
        .padding(.vertical, 8)
        .background(Color(uiColor: .tertiarySystemGroupedBackground).opacity(0.78), in: RoundedRectangle(cornerRadius: 11, style: .continuous))
    }

    private var threadFilterControl: some View {
        Picker("Thread filter", selection: $conversationFilter) {
            ForEach(ThreadConversationFilter.allCases) { filter in
                Text(filter.title).tag(filter)
            }
        }
        .pickerStyle(.segmented)
        .accessibilityLabel("Thread filter")
    }

    @ViewBuilder
    private func activeThreadSummary(_ conversation: AppleConversationData) -> some View {
        VStack(alignment: .leading, spacing: 5) {
            HStack(spacing: 8) {
                Text(threadTitle(conversation))
                    .font(.subheadline.weight(.semibold))
                    .lineLimit(1)
                Spacer(minLength: 8)
                if let project = conversation.project_label, !project.isEmpty {
                    Text(project)
                        .font(.caption2.weight(.semibold))
                        .foregroundStyle(.secondary)
                        .padding(.horizontal, 7)
                        .padding(.vertical, 3)
                        .background(Color.primary.opacity(0.07), in: Capsule())
                }
            }

            Text("\(conversation.kind.replacingOccurrences(of: "_", with: " ").capitalized) · \(relativeConversationTimestamp(conversation))")
                .font(.caption)
                .foregroundStyle(.secondary)

            if let continuation = conversation.continuation {
                Text(continuation.continuation.escalation_reason)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                    .lineLimit(2)
            }
        }
    }

    private var contextualThreadComposer: some View {
        VStack(alignment: .leading, spacing: 8) {
            if let draft = contextDraft {
                Label("Selected thread context attached", systemImage: "paperclip")
                    .font(.caption.weight(.semibold))
                Text(currentContextMatches
                     ? "Only this thread’s ID and observed revision are attached. The server verifies them."
                     : "Context changed or is unavailable. Discard it and attach again.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
                TextField("Ask about this thread", text: $contextText, axis: .vertical)
                    .textFieldStyle(.roundedBorder)
                    .disabled(contextSending)
                HStack {
                    Button("Discard context", role: .destructive) {
                        contextDraft = nil
                        contextRoute = nil
                        contextGeneration = UUID()
                        contextStatus = nil
                    }
                    .disabled(contextSending)
                    Spacer()
                    Button("Send with context") {
                        sendContextDraft(draft)
                    }
                    .buttonStyle(.borderedProminent)
                    .disabled(contextSending || !currentContextMatches ||
                              contextText.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                }
            } else {
                Button {
                    guard let selected = selectedConversation,
                          let route = store.threadViewContextRoute, route == observedThreadsRoute,
                          let draft = ConversationViewContextDraft(conversationID: selected.id, updatedAt: selected.updated_at) else { return }
                    contextDraft = draft
                    contextRoute = route
                    contextGeneration = UUID()
                    contextStatus = nil
                } label: {
                    Label("Attach selected thread context", systemImage: "paperclip")
                }
                .disabled(!store.canSubmitThreadViewContext || threadsLoading || messagesLoading ||
                          threadsError != nil || selectedConversation == nil ||
                          observedThreadsRoute != store.threadViewContextRoute || contextSending)
                if !contextText.isEmpty {
                    TextField("Unsent draft", text: $contextText, axis: .vertical)
                        .textFieldStyle(.roundedBorder)
                }
            }
            if let contextStatus {
                Text(contextStatus).font(.caption).foregroundStyle(.secondary)
            }
        }
        .onChange(of: conversationID) { _ in invalidateContextDraft() }
        .onChange(of: selectedConversation?.updated_at) { _ in invalidateContextDraft() }
        .onChange(of: store.threadViewContextRoute) { route in
            if route != contextRoute { invalidateContextDraft() }
            if route != observedThreadsRoute { observedThreadsRoute = nil }
        }
        .onDisappear {
            contextDraft = nil
            invalidateContextDraft()
        }
    }

    private func invalidateContextDraft() {
        contextRoute = nil
        contextGeneration = UUID()
    }

    private func sendContextDraft(_ draft: ConversationViewContextDraft) {
        guard !contextSending, currentContextMatches, let route = contextRoute else { return }
        contextSending = true
        let generation = contextGeneration
        let text = contextText
        Task {
            defer { contextSending = false }
            do {
                guard try await store.currentThreadViewContext(draft, route: route),
                      contextGeneration == generation, currentContextMatches else {
                    invalidateContextDraft()
                    contextStatus = "Thread changed or is unavailable. Nothing sent."
                    return
                }
                guard let _ = try await store.submitThreadViewContext(text: text, draft: draft, route: route) else {
                    contextStatus = "Context unavailable. Nothing sent."
                    return
                }
                contextText = ""
                contextDraft = nil
                contextRoute = nil
                contextStatus = "Submitted to the selected thread."
                await refreshThreads()
            } catch {
                invalidateContextDraft()
                contextStatus = "Send not confirmed. Nothing was queued; check the thread before sending again."
            }
        }
    }

    @ViewBuilder
    private var messagePreview: some View {
        VStack(alignment: .leading, spacing: 6) {
            if messagesLoading {
                ProgressView()
            } else if let threadsError, !threadsError.isEmpty, conversationMessages.isEmpty {
                statusCaption(threadsError)
            } else if conversationMessages.isEmpty {
                statusCaption(conversationID == nil ? "No thread selected" : "No messages")
            } else {
                ForEach(conversationMessages) { message in
                    VStack(alignment: .leading, spacing: 4) {
                        HStack(alignment: .firstTextBaseline, spacing: 6) {
                            Text(message.role.capitalized)
                                .font(.caption2.weight(.semibold))
                                .foregroundStyle(messageRoleColor(message.role))
                            Text(formatUnix(message.created_at))
                                .font(.caption2)
                                .foregroundStyle(.tertiary)
                        }
                        Text(messageDisplayText(message.content))
                            .font(.subheadline)
                            .foregroundStyle(.primary)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(.horizontal, 10)
                    .padding(.vertical, 8)
                    .background(Color(uiColor: .tertiarySystemGroupedBackground).opacity(0.72), in: RoundedRectangle(cornerRadius: 11, style: .continuous))
                }
            }
        }
    }

    @ViewBuilder
    private var threadContinuitySection: some View {
        DisclosureGroup {
            VStack(alignment: .leading, spacing: 10) {
                if let now = store.now,
                   let contextLine = now.context_line {
                    Text(contextLine.text)
                        .font(.caption)
                        .foregroundStyle(contextLine.fallback_used ? .secondary : .primary)
                }

                if let summary = voiceModel.continuitySummary(using: store) {
                    Text(summary.headline)
                    if let detail = summary.detail {
                        Text(detail)
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                } else {
                    Text("No local voice continuity is waiting for recovery.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }

                let entries = Array(voiceModel.history.prefix(3))
                if !entries.isEmpty {
                    ForEach(entries) { entry in
                        VStack(alignment: .leading, spacing: 4) {
                            HStack {
                                Text(entry.statusLabel)
                                    .font(.caption2)
                                    .foregroundStyle(entry.statusColor)
                                Spacer()
                                Text(formatDate(entry.createdAt))
                                    .font(.caption2)
                                    .foregroundStyle(.secondary)
                            }
                            Text(entry.transcript)
                                .font(.subheadline)
                                .lineLimit(2)
                            if let detail = entry.continuityDetail {
                                Text(detail)
                                    .font(.caption2)
                                    .foregroundStyle(.tertiary)
                            }
                        }
                        .padding(.vertical, 2)
                    }
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        } label: {
            threadSectionLabel("Continuity", icon: "waveform.path.ecg")
        }
        .tint(.secondary)
        .padding(12)
        .background(Color(uiColor: .secondarySystemGroupedBackground).opacity(0.70), in: RoundedRectangle(cornerRadius: 16, style: .continuous))
    }

    @ViewBuilder
    private func statusCaption(_ text: String) -> some View {
        Text(text)
            .font(.caption)
            .foregroundStyle(.secondary)
    }

    private func threadSectionLabel(_ text: String, icon: String) -> some View {
        Label(text, systemImage: icon)
            .font(.caption.weight(.semibold))
            .foregroundStyle(.secondary)
    }

    private func threadMetricPill(icon: String, text: String, tint: Color) -> some View {
        HStack(spacing: 4) {
            Image(systemName: icon)
                .font(.caption2.weight(.semibold))
            Text(text)
                .font(.caption2.weight(.semibold).monospacedDigit())
        }
        .foregroundStyle(tint)
        .padding(.horizontal, 8)
        .padding(.vertical, 4)
        .background(Color(uiColor: .secondarySystemGroupedBackground).opacity(0.78), in: Capsule())
        .overlay(
            Capsule()
                .stroke(tint.opacity(0.20), lineWidth: 1)
        )
    }

    private var cachedNow: NowData? {
        store.now
    }

    private var threadHints: [ThreadHint] {
        var hints: [ThreadHint] = []
        var seen: Set<String> = []

        func appendHint(id: String?, label: String) {
            let trimmed = id?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
            guard !trimmed.isEmpty else { return }
            if seen.contains(trimmed) { return }
            seen.insert(trimmed)
            hints.append(ThreadHint(threadID: trimmed, label: "\(label): \(threadIDShort(trimmed))"))
        }

        if let now = cachedNow {
            appendHint(id: now.docked_input?.raw_capture_thread_id, label: "Docked")
            appendHint(id: now.context_line?.thread_id, label: "Context")
            if let taskLane = now.task_lane {
                appendHint(id: taskLane.active?.primary_thread_id, label: "Active")
                for item in taskLane.pending.prefix(2) {
                    appendHint(id: item.primary_thread_id, label: "Pending")
                }
                for item in taskLane.recent_completed.prefix(2) {
                    appendHint(id: item.primary_thread_id, label: "Done")
                }
            }
        }

        if !hints.isEmpty {
            return hints
        }

        if let fallback = resolveConversationID(from: cachedNow) {
            hints.append(ThreadHint(threadID: fallback, label: "Current: \(threadIDShort(fallback))"))
        }

        return hints
    }

    private func useThreadHint(_ hint: ThreadHint) {
        conversationID = hint.threadID
        persistSelectedConversationID(hint.threadID)
        routeTarget = "threads"
        lastStatus = "Conversation locked to \(hint.label)."
        conversationHistory.append(
            .init(role: .system, text: "Thread switched to \(hint.threadID)")
        )
        Task { await loadMessages(for: hint.threadID) }
    }

    private func refreshThreads() async {
        threadsLoading = true
        observedThreadsRoute = nil
        let observedRoute = store.threadViewContextRoute
        defer { threadsLoading = false }

        do {
            let loadedConversations = try await store.listConversations()
            conversations = loadedConversations
            if observedRoute == store.threadViewContextRoute { observedThreadsRoute = observedRoute }

            let preferredID = resolveConversationID(in: filteredConversations)
            if preferredID != conversationID {
                conversationID = preferredID
                persistSelectedConversationID(preferredID)
            }

            if let preferredID {
                await loadMessages(for: preferredID)
            } else {
                conversationMessages = []
            }

            threadsError = nil
        } catch {
            threadsError = store.userFacingErrorMessage(error, context: "Could not load thread list.")
            conversations = []
            conversationMessages = []
        }
    }

    private func reconcileSelectedConversation() {
        let preferredID = resolveConversationID(in: filteredConversations)
        if preferredID != conversationID {
            conversationID = preferredID
            persistSelectedConversationID(preferredID)
            if let preferredID {
                Task { await loadMessages(for: preferredID) }
            } else {
                conversationMessages = []
            }
        }
    }

    private func loadMessages(for conversationID: String) async {
        messagesLoading = true
        defer { messagesLoading = false }

        do {
            conversationMessages = try await store.listConversationMessages(conversationID: conversationID)
            threadsError = nil
        } catch {
            threadsError = store.userFacingErrorMessage(error, context: "Could not load messages.")
            conversationMessages = []
        }
    }

    private func threadIDShort(_ threadID: String) -> String {
        if threadID.count <= 10 {
            return threadID
        }
        return String(threadID.prefix(6)) + "…" + String(threadID.suffix(4))
    }

    private func resolveConversationID(from now: NowData?) -> String? {
        guard let now else { return nil }
        if let threadID = now.docked_input?.raw_capture_thread_id {
            return threadID
        }
        if let threadID = now.context_line?.thread_id {
            return threadID
        }
        if let threadID = now.task_lane?.active?.primary_thread_id {
            return threadID
        }
        if let first = now.task_lane?.pending.first(where: { $0.primary_thread_id != nil }) {
            return first.primary_thread_id
        }
        if let first = now.task_lane?.recent_completed.first(where: { $0.primary_thread_id != nil }) {
            return first.primary_thread_id
        }
        return nil
    }

    private func resolveConversationID(in conversations: [AppleConversationData]) -> String? {
        if let persisted = persistedSelectedConversationID(),
           conversations.contains(where: { $0.id == persisted }) {
            return persisted
        }

        if let conversationID,
           conversations.contains(where: { $0.id == conversationID }) {
            return conversationID
        }

        if let hintedID = resolveConversationID(from: cachedNow),
           conversations.contains(where: { $0.id == hintedID }) {
            return hintedID
        }

        return conversations.first?.id
    }

    private func persistedSelectedConversationID() -> String? {
        let value = UserDefaults.standard.string(forKey: Self.selectedConversationDefaultsKey)?
            .trimmingCharacters(in: .whitespacesAndNewlines)
        return (value?.isEmpty ?? true) ? nil : value
    }

    private func persistSelectedConversationID(_ conversationID: String?) {
        if let conversationID = conversationID?.trimmingCharacters(in: .whitespacesAndNewlines),
           !conversationID.isEmpty {
            UserDefaults.standard.set(conversationID, forKey: Self.selectedConversationDefaultsKey)
        } else {
            UserDefaults.standard.removeObject(forKey: Self.selectedConversationDefaultsKey)
        }
    }

    private func conversationMatchesFilter(_ conversation: AppleConversationData) -> Bool {
        switch conversationFilter {
        case .active:
            return !conversation.archived
        case .needsReview:
            return conversation.continuation != nil
        case .archived:
            return conversation.archived
        case .all:
            return true
        }
    }

    private func conversationMatchesSearch(_ conversation: AppleConversationData) -> Bool {
        let query = searchText.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !query.isEmpty else { return true }
        let haystack = [
            threadTitle(conversation),
            conversationPreview(conversation) ?? "",
            conversation.kind,
            conversation.project_label ?? "",
            conversation.id,
        ].joined(separator: " ").lowercased()
        return haystack.contains(query.lowercased())
    }

    private func threadTitle(_ conversation: AppleConversationData) -> String {
        if let title = conversation.title?.trimmingCharacters(in: .whitespacesAndNewlines), !title.isEmpty {
            return title
        }
        if let escalation = conversation.continuation?.continuation.escalation_reason.trimmingCharacters(in: .whitespacesAndNewlines),
           !escalation.isEmpty {
            return escalation
        }
        if let openTarget = conversation.continuation?.continuation.open_target.trimmingCharacters(in: .whitespacesAndNewlines),
           !openTarget.isEmpty {
            return openTarget.replacingOccurrences(of: "_", with: " ").capitalized
        }
        return conversation.kind.replacingOccurrences(of: "_", with: " ").capitalized
    }

    private func conversationPreview(_ conversation: AppleConversationData) -> String? {
        if let escalation = conversation.continuation?.continuation.escalation_reason.trimmingCharacters(in: .whitespacesAndNewlines),
           !escalation.isEmpty {
            return escalation
        }
        if let lifecycle = conversation.continuation?.lifecycle_stage?.trimmingCharacters(in: .whitespacesAndNewlines),
           !lifecycle.isEmpty {
            return lifecycle.replacingOccurrences(of: "_", with: " ").capitalized
        }
        return nil
    }

    private func relativeConversationTimestamp(_ conversation: AppleConversationData) -> String {
        let ts = conversation.last_message_at ?? conversation.updated_at
        let diff = max(0, Int(Date().timeIntervalSince1970) - ts)
        if diff < 60 {
            return "now"
        }
        if diff < 3600 {
            return "\(diff / 60)m ago"
        }
        if diff < 86_400 {
            return "\(diff / 3600)h ago"
        }
        return "\(diff / 86_400)d ago"
    }

    private func messageRoleColor(_ role: String) -> Color {
        switch role {
        case "user":
            return .blue
        case "assistant":
            return .green
        default:
            return .orange
        }
    }

    private func messageDisplayText(_ content: JSONValue) -> String {
        switch content {
        case .object(let value):
            if let text = value["text"]?.compactText,
               !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                return text
            }
            if let content = value["content"]?.compactText,
               !content.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                return content
            }
            if let summary = value["summary"]?.compactText,
               !summary.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                return summary
            }
            return content.compactText
        default:
            return content.compactText
        }
    }

    private enum ChatRole: String {
        case user
        case assistant
        case system
    }

    private enum ThreadConversationFilter: String, CaseIterable, Identifiable {
        case active
        case needsReview
        case archived
        case all

        var id: String { rawValue }

        var title: String {
            switch self {
            case .active:
                return "Active"
            case .needsReview:
                return "Review"
            case .archived:
                return "Archived"
            case .all:
                return "All"
            }
        }
    }

    private struct ChatHistoryRow: Identifiable {
        let id = UUID()
        let role: ChatRole
        let text: String
        let detail: String?
        let timestamp: Date

        init(role: ChatRole, text: String, detail: String? = nil, timestamp: Date = Date()) {
            self.role = role
            self.text = text
            self.detail = detail
            self.timestamp = timestamp
        }

        var actorLabel: String {
            role.rawValue.capitalized
        }

        var actorColor: Color {
            switch role {
            case .user:
                return .blue
            case .assistant:
                return .green
            case .system:
                return .orange
            }
        }
    }

    private struct ThreadHint: Identifiable, Hashable {
        let threadID: String
        let label: String

        var id: String { threadID + label }
    }
}

private func showNowBucketCount(_ bucket: NowHeaderBucketData) -> Bool {
    switch bucket.count_display {
    case .always_show:
        return true
    case .show_nonzero, .hidden_until_active:
        return bucket.count > 0
    }
}

private func nowHeaderBucketLabel(_ kind: NowHeaderBucketKindData) -> String {
    switch kind {
    case .threads_by_type:
        return "Threads"
    case .needs_input:
        return "Needs input"
    case .new_nudges:
        return "Nudges"
    case .search_filter:
        return "Filter"
    case .snoozed:
        return "Snoozed"
    case .review_apply:
        return "Review"
    case .reflow:
        return "Reflow"
    case .follow_up:
        return "Follow up"
    }
}

private func nowMeshStateLabel(_ state: NowMeshSyncStateData) -> String {
    switch state {
    case .synced:
        return "Synced"
    case .stale:
        return "Stale"
    case .local_only:
        return "Local only"
    case .offline:
        return "Offline"
    }
}

private func nowBarKindLabel(_ kind: NowNudgeBarKindData) -> String {
    switch kind {
    case .nudge:
        return "Nudge"
    case .needs_input:
        return "Needs input"
    case .review_request:
        return "Review"
    case .reflow_proposal:
        return "Reflow"
    case .thread_continuation:
        return "Thread"
    case .trust_warning:
        return "Trust"
    case .freshness_warning:
        return "Freshness"
    }
}

private func nowBarKindIcon(_ kind: NowNudgeBarKindData) -> String {
    switch kind {
    case .nudge:
        return "exclamationmark.triangle"
    case .needs_input:
        return "questionmark.circle"
    case .review_request:
        return "tray.full"
    case .reflow_proposal:
        return "arrow.triangle.2.circlepath"
    case .thread_continuation:
        return "bubble.left.and.bubble.right"
    case .trust_warning:
        return "shield.lefthalf.filled"
    case .freshness_warning:
        return "clock.arrow.circlepath"
    }
}

private struct TopAlignedScrollContent: ViewModifier {
    func body(content: Content) -> some View {
        if #available(iOS 17.0, *) {
            content.contentMargins(.top, 0, for: .scrollContent)
        } else {
            content
        }
    }
}

private enum NowScrollCoordinateSpace {
    static let name = "vel-now-scroll"
}

private struct NowHeaderFadePreferenceKey: PreferenceKey {
    static var defaultValue = false

    static func reduce(value: inout Bool, nextValue: () -> Bool) {
        value = value || nextValue()
    }
}

private struct SurfaceHeaderFadePreferenceKey: PreferenceKey {
    static var defaultValue = false

    static func reduce(value: inout Bool, nextValue: () -> Bool) {
        value = value || nextValue()
    }
}

private struct ScrollEdgeContentMask: ViewModifier {
    let topHeight: CGFloat
    let bottomHeight: CGFloat

    func body(content: Content) -> some View {
        content
            .mask {
                GeometryReader { proxy in
                    let bottomClearHeight = min(36, bottomHeight)
                    let bottomFadeHeight = max(0, bottomHeight - bottomClearHeight)
                    VStack(spacing: 0) {
                        LinearGradient(
                            colors: [
                                Color.black.opacity(0),
                                Color.black
                            ],
                            startPoint: .top,
                            endPoint: .bottom
                        )
                        .frame(height: topHeight)

                        Color.black
                            .frame(height: max(0, proxy.size.height - topHeight - bottomFadeHeight - bottomClearHeight))

                        LinearGradient(
                            colors: [
                                Color.black,
                                Color.black.opacity(0)
                            ],
                            startPoint: .top,
                            endPoint: .bottom
                        )
                        .frame(height: bottomFadeHeight)

                        Color.black.opacity(0)
                            .frame(height: bottomClearHeight)
                    }
                }
            }
    }
}

private struct ActiveTaskPillBackground: View {
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var isBreathing = false

    var body: some View {
        activeFill(phase: reduceMotion ? 0.5 : (isBreathing ? 1 : 0))
            .onAppear {
                guard !reduceMotion else { return }
                withAnimation(.easeInOut(duration: 3.8).repeatForever(autoreverses: true)) {
                    isBreathing = true
                }
            }
            .onChange(of: reduceMotion) { newValue in
                if newValue {
                    isBreathing = false
                } else {
                    withAnimation(.easeInOut(duration: 3.8).repeatForever(autoreverses: true)) {
                        isBreathing = true
                    }
                }
            }
        }

    @ViewBuilder
    private func activeFill(phase: Double) -> some View {
        let fillOpacity = 0.11 + phase * 0.025
        let glassOpacity = 0.10 + phase * 0.035

        if #available(iOS 26.0, *) {
            RoundedRectangle(cornerRadius: 14, style: .continuous)
                .fill(Color.orange.opacity(fillOpacity))
                .glassEffect(
                    .regular
                        .tint(Color.orange.opacity(glassOpacity))
                        .interactive(),
                    in: .rect(cornerRadius: 14)
                )
        } else {
            RoundedRectangle(cornerRadius: 14, style: .continuous)
                .fill(Color.orange.opacity(fillOpacity))
        }
    }
}

private struct SurfaceHeaderScrimBackground: View {
    var body: some View {
        VStack(spacing: 0) {
            Spacer(minLength: 0)
            LinearGradient(
                colors: [
                    Color.black.opacity(0),
                    Color.black.opacity(0.52)
                ],
                startPoint: .top,
                endPoint: .bottom
            )
            .frame(height: 18)
        }
        .frame(height: 32)
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }
}

private struct SurfaceSectionCard<Content: View>: View {
    let title: String
    let content: Content

    init(_ title: String, @ViewBuilder content: () -> Content) {
        self.title = title
        self.content = content()
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(title)
                .font(.headline)
                .foregroundStyle(.secondary)
            content
        }
        .padding(16)
        .background(
            RoundedRectangle(cornerRadius: 14, style: .continuous)
                .fill(Color(uiColor: .secondarySystemGroupedBackground))
        )
        .overlay(
            RoundedRectangle(cornerRadius: 14, style: .continuous)
                .stroke(Color.primary.opacity(0.05), lineWidth: 1)
        )
        .shadow(color: Color.black.opacity(0.04), radius: 14, x: 0, y: 8)
    }
}

private struct CompactPanel<Content: View>: View {
    let content: Content

    init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    var body: some View {
        content
            .padding(8)
            .background(
                RoundedRectangle(cornerRadius: 10, style: .continuous)
                    .fill(Color(uiColor: .secondarySystemGroupedBackground))
            )
            .overlay(
                RoundedRectangle(cornerRadius: 10, style: .continuous)
                    .stroke(Color.primary.opacity(0.05), lineWidth: 1)
            )
    }
}

private struct FloatingComposerDock: View {
    @Binding var selectedSurface: AppleSurface
    @Binding var text: String
    @ObservedObject var store: VelClientStore
    @ObservedObject var voiceModel: VoiceCaptureModel
    let onOpenCapture: () -> Void
    let onOpenVoice: () -> Void
    let onSubmitText: (String) -> Void

    @FocusState private var composerFocused: Bool
    @Namespace private var glassNamespace
    @State private var attachmentMenuPresented = false
    @State private var selectedPhotoItem: PhotosPickerItem?
    @State private var fileImporterPresented = false
    @State private var cameraPresented = false
    @State private var attachmentDrafts: [ComposerAttachmentDraft] = []
    @State private var attachmentError: String?
    @State private var composerToast: ComposerToast?
    @State private var voiceComposerBaseText = ""
    @State private var voiceComposerSyncActive = false
    @State private var isApplyingVoiceTranscript = false
    @State private var lastVoiceSyncedText = ""
    private let dockMaxWidth: CGFloat = 432

    private var trimmedText: String {
        text.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private var canSubmit: Bool {
        !trimmedText.isEmpty || !attachmentDrafts.isEmpty
    }

    private var voiceStatusLabel: String {
        if voiceModel.isRecording {
            return voiceModel.transcript.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
                ? "Listening"
                : "Transcribing"
        }
        return composerToast?.message ?? ""
    }

    private var voiceStatusKind: ComposerToastKind {
        voiceModel.isRecording ? .active : (composerToast?.kind ?? .status)
    }

    private var inlineVoiceCaptureAvailable: Bool {
#if targetEnvironment(simulator)
        return false
#else
        return true
#endif
    }

    var body: some View {
        Group {
            if #available(iOS 26.0, *) {
                GlassEffectContainer(spacing: 5) {
                    dockContent(useGlass: true)
                }
            } else {
                dockContent(useGlass: false)
            }
        }
        .shadow(color: Color.black.opacity(0.18), radius: 16, x: 0, y: 8)
        .padding(.horizontal, 12)
        .padding(.top, 2)
        .padding(.bottom, -16)
        .animation(.spring(response: 0.28, dampingFraction: 0.82), value: selectedSurface)
        .onChange(of: selectedPhotoItem) { item in
            attachmentMenuPresented = false
            Task { await enqueuePhotoAttachment(from: item) }
        }
        .onChange(of: voiceModel.transcript) { transcript in
            syncComposerText(with: transcript)
        }
        .onChange(of: voiceModel.isRecording) { isRecording in
            if !isRecording {
                syncComposerText(with: voiceModel.transcript)
                voiceComposerSyncActive = false
            }
        }
        .onChange(of: text) { updatedText in
            guard voiceComposerSyncActive, !isApplyingVoiceTranscript else { return }
            if updatedText != lastVoiceSyncedText {
                voiceComposerSyncActive = false
            }
        }
        .onChange(of: voiceModel.errorMessage) { message in
            showComposerToast(message, kind: .error)
        }
        .onChange(of: store.errorMessage) { message in
            showComposerToast(message, kind: .error)
        }
        .fileImporter(
            isPresented: $fileImporterPresented,
            allowedContentTypes: [.item],
            allowsMultipleSelection: true
        ) { result in
            enqueueFileAttachments(from: result)
        }
#if canImport(UIKit)
        .fullScreenCover(isPresented: $cameraPresented) {
            ComposerCameraPicker { image in
                enqueueCameraAttachment(image)
            }
            .ignoresSafeArea()
        }
#endif
    }

    @ViewBuilder
    private func dockContent(useGlass: Bool) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            if !attachmentDrafts.isEmpty {
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 5) {
                        ForEach(attachmentDrafts) { attachment in
                            composerAttachmentChip(attachment)
                        }
                    }
                    .padding(.horizontal, 4)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }

            if voiceModel.isRecording || composerToast != nil {
                composerVoiceStatus
            }

            VStack(spacing: 3) {
                HStack(alignment: .center, spacing: 7) {
                    attachmentMenuButton(useGlass: useGlass)

                    TextField("Ask, capture, or talk to Vel", text: $text, axis: .vertical)
                        .focused($composerFocused)
                        .textInputAutocapitalization(.sentences)
                        .submitLabel(.send)
                        .lineLimit(1...2)
                        .font(.callout)
                        .padding(.leading, 11)
                        .padding(.trailing, 11)
                        .padding(.vertical, 8)
                        .frame(minHeight: 38)
                        .foregroundStyle(Color.primary)
                        .background {
                            ComposerTextFieldBackground(namespace: glassNamespace, useGlass: useGlass)
                        }
                        .accessibilityLabel("Ask, capture, or talk to Vel")
                        .onSubmit {
                            submitComposerPayload()
                        }
                        .layoutPriority(1)

                    if canSubmit {
                        ComposerSubmitButton(
                            size: 34,
                            useGlass: useGlass,
                            namespace: glassNamespace,
                            id: "send",
                            action: submitComposerPayload
                        )
                    } else if inlineVoiceCaptureAvailable {
                        ComposerVoiceButton(
                            isRecording: voiceModel.isRecording,
                            accessibilityLabel: voiceModel.isRecording ? "Stop voice capture" : "Start voice capture",
                            foreground: voiceModel.isRecording ? .orange : .secondary,
                            tint: voiceModel.isRecording ? Color.orange.opacity(0.34) : Color(uiColor: .systemFill).opacity(0.48),
                            size: 34,
                            useGlass: useGlass,
                            namespace: glassNamespace,
                            id: "voice",
                            action: toggleInlineVoiceCapture,
                            longPressAction: openDuplexVoice
                        )
                    } else {
                        ComposerUnavailableVoiceButton(
                            size: 34,
                            useGlass: useGlass,
                            namespace: glassNamespace,
                            id: "voice"
                        )
                    }
                }
                .frame(maxWidth: .infinity)
                .padding(.horizontal, 8)
                .padding(.vertical, 7)
                .background {
                    FloatingComposerDockBackground(namespace: glassNamespace, useGlass: useGlass)
                }
                .zIndex(1)

                ComposerSurfaceStack(
                    selectedSurface: $selectedSurface,
                    namespace: glassNamespace,
                    useGlass: useGlass
                )
            }

            if let attachmentError, !attachmentError.isEmpty {
                Text(attachmentError)
                    .font(.caption2)
                    .foregroundStyle(.red)
                    .lineLimit(1)
                    .padding(.horizontal, 12)
            }
        }
        .frame(maxWidth: dockMaxWidth, alignment: .bottom)
    }

    private var composerVoiceStatus: some View {
        HStack(spacing: 7) {
            VoiceRecordingPulse(isActive: voiceModel.isRecording)

            Text(voiceStatusLabel)
                .font(.caption2.weight(.semibold))
                .foregroundStyle(voiceStatusForeground)
                .lineLimit(1)

            if voiceModel.isRecording {
                Spacer(minLength: 4)
                Text("Tap mic to stop")
                    .font(.caption2)
                    .foregroundStyle(.tertiary)
            }
        }
        .padding(.horizontal, 10)
        .padding(.vertical, 5)
        .background(
            voiceStatusBackground,
            in: Capsule()
        )
        .transition(.move(edge: .bottom).combined(with: .opacity))
        .animation(.easeOut(duration: 0.18), value: voiceStatusLabel)
    }

    private var voiceStatusForeground: Color {
        switch voiceStatusKind {
        case .active:
            return .orange
        case .error:
            return .red
        case .status:
            return .secondary
        }
    }

    private var voiceStatusBackground: Color {
        switch voiceStatusKind {
        case .active:
            return Color.orange.opacity(0.10)
        case .error:
            return Color.red.opacity(0.12)
        case .status:
            return Color(uiColor: .systemFill).opacity(0.42)
        }
    }

    @ViewBuilder
    private func attachmentMenuButton(useGlass: Bool) -> some View {
        Button {
            attachmentMenuPresented.toggle()
        } label: {
            Image(systemName: "plus")
                .font(.system(size: 15, weight: .semibold))
                .frame(width: 34, height: 34)
                .foregroundStyle(.secondary)
                .contentShape(Circle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel("Add attachment")
        .modifier(ComposerActionGlassModifier(
            id: "capture",
            namespace: glassNamespace,
            tint: Color(uiColor: .systemFill).opacity(0.48),
            useGlass: useGlass
        ))
        .popover(isPresented: $attachmentMenuPresented, attachmentAnchor: .point(.top), arrowEdge: .bottom) {
            ComposerAttachmentMenu(
                selectedPhotoItem: $selectedPhotoItem,
                canUseCamera: composerCameraAvailable,
                onOpenCapture: {
                    attachmentMenuPresented = false
                    onOpenCapture()
                },
                onOpenFiles: {
                    attachmentMenuPresented = false
                    fileImporterPresented = true
                },
                onOpenCamera: {
                    attachmentMenuPresented = false
                    cameraPresented = true
                }
            )
            .modifier(ComposerPopoverAdaptationModifier())
            .padding(4)
        }
    }

    @ViewBuilder
    private func composerAttachmentChip(_ attachment: ComposerAttachmentDraft) -> some View {
        HStack(spacing: 4) {
            Image(systemName: attachment.kind == .image ? "photo" : "doc")
            Text(attachment.name)
                .lineLimit(1)
            Button {
                attachmentDrafts.removeAll { $0.id == attachment.id }
            } label: {
                Image(systemName: "xmark")
                    .font(.caption2.weight(.bold))
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Remove \(attachment.name)")
        }
        .font(.caption2.weight(.medium))
        .foregroundStyle(.secondary)
        .padding(.horizontal, 7)
        .padding(.vertical, 3)
        .background(Color.primary.opacity(0.08), in: Capsule())
    }

    private var composerCameraAvailable: Bool {
#if canImport(UIKit)
        UIImagePickerController.isSourceTypeAvailable(.camera)
#else
        false
#endif
    }

    private func submitComposerPayload() {
        guard canSubmit else {
            onOpenCapture()
            return
        }
        let payload = composerPayload()
        let status = submitStatusMessage(for: selectedSurface)
        attachmentDrafts = []
        attachmentError = nil
        text = ""
        composerFocused = false
        showComposerToast(status, kind: .status)
        onSubmitText(payload)
    }

    private func submitStatusMessage(for surface: AppleSurface) -> String {
        switch surface {
        case .now:
            return store.isReachable ? "Task added." : "Task queued for sync."
        case .threads:
            return store.isReachable ? "Sent to Threads." : "Thread note queued for sync."
        case .system:
            return store.isReachable ? "System note sent." : "System note queued for sync."
        }
    }

    private func composerPayload() -> String {
        guard !attachmentDrafts.isEmpty else { return trimmedText }
        var lines: [String] = []
        if !trimmedText.isEmpty {
            lines.append(trimmedText)
            lines.append("")
        }
        lines.append("attachments:")
        for attachment in attachmentDrafts {
            lines.append("- kind: \(attachment.kind.rawValue)")
            lines.append("  name: \(attachment.name)")
            if let mimeType = attachment.mimeType {
                lines.append("  mime_type: \(mimeType)")
            }
            if let sizeBytes = attachment.sizeBytes {
                lines.append("  size_bytes: \(sizeBytes)")
            }
        }
        return lines.joined(separator: "\n")
    }

    private func toggleInlineVoiceCapture() {
        guard inlineVoiceCaptureAvailable else {
            showComposerToast("Voice capture is unavailable in this simulator. Try a physical iPhone for microphone transcription.", kind: .error)
            return
        }

        if voiceModel.isRecording {
            Task {
                await voiceModel.toggleRecording(using: store)
                syncComposerText(with: voiceModel.transcript)
                voiceComposerSyncActive = false
            }
            return
        }

        voiceComposerBaseText = text
        voiceComposerSyncActive = true
        lastVoiceSyncedText = text
        composerFocused = false
        Task {
            await voiceModel.toggleRecording(using: store)
            if !voiceModel.isRecording {
                voiceComposerSyncActive = false
            }
        }
    }

    private func openDuplexVoice() {
        guard inlineVoiceCaptureAvailable else {
            showComposerToast("Voice capture is unavailable in this simulator. Try a physical iPhone for microphone transcription.", kind: .error)
            return
        }

        if voiceModel.isRecording {
            Task {
                await voiceModel.toggleRecording(using: store)
                syncComposerText(with: voiceModel.transcript)
                voiceComposerSyncActive = false
                onOpenVoice()
            }
        } else {
            onOpenVoice()
        }
    }

    private func syncComposerText(with transcript: String) {
        guard voiceComposerSyncActive else { return }
        let nextText = mergedVoiceComposerText(base: voiceComposerBaseText, transcript: transcript)
        isApplyingVoiceTranscript = true
        text = nextText
        lastVoiceSyncedText = nextText
        isApplyingVoiceTranscript = false
    }

    private func mergedVoiceComposerText(base: String, transcript: String) -> String {
        let cleanBase = base.trimmingCharacters(in: .whitespacesAndNewlines)
        let cleanTranscript = transcript.trimmingCharacters(in: .whitespacesAndNewlines)
        if cleanTranscript.isEmpty {
            return base
        }
        if cleanBase.isEmpty {
            return cleanTranscript
        }
        return "\(cleanBase) \(cleanTranscript)"
    }

    private func showComposerToast(_ message: String?, kind: ComposerToastKind, duration: TimeInterval = 3.2) {
        let trimmed = message?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        guard !trimmed.isEmpty else { return }

        let toast = ComposerToast(message: trimmed, kind: kind)
        withAnimation(.easeOut(duration: 0.18)) {
            composerToast = toast
        }

        DispatchQueue.main.asyncAfter(deadline: .now() + duration) {
            guard composerToast?.id == toast.id else { return }
            withAnimation(.easeOut(duration: 0.2)) {
                composerToast = nil
            }
        }
    }

    @MainActor
    private func enqueuePhotoAttachment(from item: PhotosPickerItem?) async {
        guard let item else { return }
        defer { selectedPhotoItem = nil }
        do {
            guard let data = try await item.loadTransferable(type: Data.self) else {
                setAttachmentError("Could not load selected image.")
                return
            }
            let name = item.itemIdentifier.map { "photo-\($0.suffix(8)).jpg" } ?? "photo.jpg"
            attachmentDrafts.append(ComposerAttachmentDraft(kind: .image, name: name, mimeType: "image/jpeg", sizeBytes: data.count))
            attachmentError = nil
        } catch {
            setAttachmentError("Image import failed: \(error.localizedDescription)")
        }
    }

    private func enqueueFileAttachments(from result: Result<[URL], Error>) {
        do {
            let urls = try result.get()
            for url in urls {
                let started = url.startAccessingSecurityScopedResource()
                defer {
                    if started {
                        url.stopAccessingSecurityScopedResource()
                    }
                }
                let size = (try? url.resourceValues(forKeys: [.fileSizeKey]).fileSize).flatMap { $0 }
                attachmentDrafts.append(ComposerAttachmentDraft(kind: .file, name: url.lastPathComponent, mimeType: nil, sizeBytes: size))
            }
            attachmentError = nil
        } catch {
            setAttachmentError("File import failed: \(error.localizedDescription)")
        }
    }

#if canImport(UIKit)
    private func enqueueCameraAttachment(_ image: UIImage) {
        guard let data = image.jpegData(compressionQuality: 0.82) else {
            setAttachmentError("Camera image could not be encoded.")
            return
        }
        let timestamp = DateFormatter.composerAttachmentTimestamp.string(from: Date())
        attachmentDrafts.append(ComposerAttachmentDraft(kind: .image, name: "camera-\(timestamp).jpg", mimeType: "image/jpeg", sizeBytes: data.count))
        attachmentError = nil
    }
#endif

    private func setAttachmentError(_ message: String) {
        attachmentError = message
        showComposerToast(message, kind: .error)
        DispatchQueue.main.asyncAfter(deadline: .now() + 3.2) {
            guard attachmentError == message else { return }
            withAnimation(.easeOut(duration: 0.2)) {
                attachmentError = nil
            }
        }
    }
}

private enum ComposerToastKind: Equatable {
    case active
    case error
    case status
}

private struct ComposerToast: Identifiable, Equatable {
    let id = UUID()
    let message: String
    let kind: ComposerToastKind
}

private enum ComposerAttachmentKind: String {
    case file
    case image
}

private struct ComposerAttachmentDraft: Identifiable, Equatable {
    let id = UUID()
    let kind: ComposerAttachmentKind
    let name: String
    let mimeType: String?
    let sizeBytes: Int?
}

private struct ComposerAttachmentMenu: View {
    @Binding var selectedPhotoItem: PhotosPickerItem?
    let canUseCamera: Bool
    let onOpenCapture: () -> Void
    let onOpenFiles: () -> Void
    let onOpenCamera: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            ComposerAttachmentMenuButton(
                title: "New capture",
                systemImage: "square.and.pencil",
                action: onOpenCapture
            )

            PhotosPicker(
                selection: $selectedPhotoItem,
                matching: .images,
                photoLibrary: .shared()
            ) {
                ComposerAttachmentMenuRow(title: "Photo library", systemImage: "photo.on.rectangle.angled")
            }
            .buttonStyle(.plain)

            ComposerAttachmentMenuButton(
                title: "Camera",
                systemImage: "camera",
                action: onOpenCamera
            )
            .disabled(!canUseCamera)
            .opacity(canUseCamera ? 1 : 0.42)

            Divider()
                .padding(.vertical, 3)

            ComposerAttachmentMenuButton(
                title: "Files",
                systemImage: "doc",
                action: onOpenFiles
            )
        }
        .frame(width: 220)
        .padding(8)
    }
}

private struct ComposerAttachmentMenuButton: View {
    let title: String
    let systemImage: String
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            ComposerAttachmentMenuRow(title: title, systemImage: systemImage)
        }
        .buttonStyle(.plain)
    }
}

private struct ComposerAttachmentMenuRow: View {
    let title: String
    let systemImage: String

    var body: some View {
        Label {
            Text(title)
                .font(.callout.weight(.medium))
        } icon: {
            Image(systemName: systemImage)
                .font(.callout.weight(.semibold))
                .frame(width: 22)
                .foregroundStyle(.secondary)
        }
        .foregroundStyle(.primary)
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.horizontal, 10)
        .padding(.vertical, 9)
        .contentShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
    }
}

private struct ComposerPopoverAdaptationModifier: ViewModifier {
    func body(content: Content) -> some View {
        if #available(iOS 16.4, *) {
            content.presentationCompactAdaptation(.popover)
        } else {
            content
        }
    }
}

#if canImport(UIKit)
private struct ComposerCameraPicker: UIViewControllerRepresentable {
    let onSelect: (UIImage) -> Void
    @Environment(\.dismiss) private var dismiss

    func makeCoordinator() -> Coordinator {
        Coordinator(parent: self)
    }

    func makeUIViewController(context: Context) -> UIImagePickerController {
        let picker = UIImagePickerController()
        picker.sourceType = .camera
        picker.allowsEditing = false
        picker.delegate = context.coordinator
        return picker
    }

    func updateUIViewController(_ uiViewController: UIImagePickerController, context: Context) {}

    final class Coordinator: NSObject, UINavigationControllerDelegate, UIImagePickerControllerDelegate {
        private let parent: ComposerCameraPicker

        init(parent: ComposerCameraPicker) {
            self.parent = parent
        }

        func imagePickerController(
            _ picker: UIImagePickerController,
            didFinishPickingMediaWithInfo info: [UIImagePickerController.InfoKey: Any]
        ) {
            if let image = info[.originalImage] as? UIImage {
                parent.onSelect(image)
            }
            parent.dismiss()
        }

        func imagePickerControllerDidCancel(_ picker: UIImagePickerController) {
            parent.dismiss()
        }
    }
}
#endif

private extension DateFormatter {
    static let composerAttachmentTimestamp: DateFormatter = {
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.dateFormat = "yyyyMMdd-HHmmss"
        return formatter
    }()
}

private struct ComposerSurfaceStack: View {
    @Binding var selectedSurface: AppleSurface
    let namespace: Namespace.ID
    let useGlass: Bool

    private let orbSize: CGFloat = 34

    private var selectedIndex: Int {
        AppleSurface.allCases.firstIndex(of: selectedSurface) ?? 0
    }

    var body: some View {
        HStack(alignment: .center, spacing: -3) {
            ForEach(AppleSurface.allCases) { surface in
                surfaceOrb(surface)
                    .zIndex(surface == selectedSurface ? 2 : 1)
            }
        }
        .padding(.horizontal, 4)
        .padding(.vertical, 2)
        .background {
            if useGlass, #available(iOS 26.0, *) {
                Capsule()
                    .fill(Color(uiColor: .secondarySystemBackground).opacity(0.20))
                    .glassEffectID("composer-surface-orb-rail", in: namespace)
            } else {
                Capsule()
                    .fill(.ultraThinMaterial)
                    .overlay {
                        Capsule()
                            .fill(Color(uiColor: .secondarySystemBackground).opacity(0.32))
                    }
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel("Surface")
        .gesture(
            DragGesture(minimumDistance: 10)
                .onEnded { value in
                    selectSurfaceFromDrag(value.translation.width)
                }
        )
    }

    private func surfaceOrb(_ surface: AppleSurface) -> some View {
        let isActive = surface == selectedSurface
        return Button {
            withAnimation(.spring(response: 0.24, dampingFraction: 0.82)) {
                selectedSurface = surface
            }
        } label: {
            Image(systemName: surface.systemImage)
                .font(.system(size: isActive ? 15 : 13, weight: .semibold))
                .frame(width: isActive ? orbSize + 8 : orbSize, height: isActive ? orbSize + 8 : orbSize)
                .foregroundStyle(isActive ? Color.orange : Color.secondary)
                .contentShape(Circle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(surface.title)
        .accessibilityAddTraits(isActive ? [.isSelected] : [])
        .modifier(SurfaceOrbGlassModifier(
            id: surface.id,
            namespace: namespace,
            isActive: isActive,
            showsLabel: false,
            useGlass: useGlass
        ))
        .animation(.spring(response: 0.24, dampingFraction: 0.82), value: selectedSurface)
    }

    private func selectSurfaceFromDrag(_ width: CGFloat) {
        guard abs(width) >= 18 else { return }
        let delta = width < 0 ? 1 : -1
        let nextIndex = min(max(selectedIndex + delta, 0), AppleSurface.allCases.count - 1)
        guard nextIndex != selectedIndex else { return }
        withAnimation(.spring(response: 0.24, dampingFraction: 0.82)) {
            selectedSurface = AppleSurface.allCases[nextIndex]
        }
    }
}

private struct FloatingComposerDockBackground: View {
    let namespace: Namespace.ID
    let useGlass: Bool

    var body: some View {
        if useGlass, #available(iOS 26.0, *) {
            Capsule()
                .fill(Color(uiColor: .secondarySystemBackground).opacity(0.66))
                .overlay {
                    Capsule()
                        .stroke(Color.white.opacity(0.08), lineWidth: 1)
                }
                .glassEffectID("composer-base", in: namespace)
        } else {
            Capsule()
                .fill(.ultraThinMaterial)
                .overlay {
                    Capsule()
                        .fill(Color(uiColor: .secondarySystemBackground).opacity(0.58))
                }
                .overlay {
                    Capsule()
                        .stroke(Color.white.opacity(0.08), lineWidth: 1)
                }
        }
    }
}

private struct ComposerTextFieldBackground: View {
    let namespace: Namespace.ID
    let useGlass: Bool

    var body: some View {
        if useGlass, #available(iOS 26.0, *) {
            Capsule()
                .fill(Color(uiColor: .tertiarySystemBackground).opacity(0.74))
                .overlay {
                    Capsule()
                        .stroke(Color.white.opacity(0.10), lineWidth: 1)
                }
                .glassEffectID("composer-text-field", in: namespace)
        } else {
            Capsule()
                .fill(Color(uiColor: .tertiarySystemBackground).opacity(0.74))
                .overlay {
                    Capsule()
                        .stroke(Color.white.opacity(0.10), lineWidth: 1)
                }
        }
    }
}

private struct ComposerActionButton: View {
    let systemImage: String
    let accessibilityLabel: String
    let foreground: Color
    let tint: Color
    let size: CGFloat
    let useGlass: Bool
    let namespace: Namespace.ID
    let id: String
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            Image(systemName: systemImage)
                .font(.system(size: 15, weight: .semibold))
                .frame(width: size, height: size)
                .foregroundStyle(foreground)
                .contentShape(Circle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(accessibilityLabel)
        .modifier(ComposerActionGlassModifier(
            id: id,
            namespace: namespace,
            tint: tint,
            useGlass: useGlass
        ))
    }
}

private struct ComposerVoiceButton: View {
    let isRecording: Bool
    let accessibilityLabel: String
    let foreground: Color
    let tint: Color
    let size: CGFloat
    let useGlass: Bool
    let namespace: Namespace.ID
    let id: String
    let action: () -> Void
    let longPressAction: () -> Void

    @State private var pulseExpanded = false
    @State private var longPressArmed = false

    var body: some View {
        ZStack {
            if isRecording || longPressArmed {
                Circle()
                    .stroke(Color.orange.opacity(longPressArmed ? 0.48 : 0.34), lineWidth: 2)
                    .frame(width: size + 10, height: size + 10)
                    .scaleEffect(longPressArmed ? 1.04 : (pulseExpanded ? 1.14 : 0.94))
                    .opacity(longPressArmed ? 0.88 : (pulseExpanded ? 0.78 : 0.38))
                    .animation(
                        .easeInOut(duration: 0.86).repeatForever(autoreverses: true),
                        value: pulseExpanded
                    )
            }

            Image(systemName: isRecording ? "stop.fill" : "mic.fill")
                .font(.system(size: 15, weight: .semibold))
                .frame(width: size, height: size)
                .foregroundStyle(foreground)
                .contentShape(Circle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(accessibilityLabel)
        .accessibilityHint("Touch and hold to open voice.")
        .modifier(ComposerActionGlassModifier(
            id: id,
            namespace: namespace,
            tint: tint,
            useGlass: useGlass
        ))
        .onTapGesture(perform: action)
        .onLongPressGesture(
            minimumDuration: 0.45,
            maximumDistance: 24,
            perform: {
                longPressAction()
                longPressArmed = false
            },
            onPressingChanged: { pressing in
                withAnimation(.easeOut(duration: 0.12)) {
                    longPressArmed = pressing
                }
            }
        )
        .onAppear {
            pulseExpanded = isRecording
        }
        .onChange(of: isRecording) { recording in
            pulseExpanded = recording
        }
    }
}

private struct ComposerSubmitButton: View {
    let size: CGFloat
    let useGlass: Bool
    let namespace: Namespace.ID
    let id: String
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            Image(systemName: "arrow.up")
                .font(.system(size: 15, weight: .bold))
                .frame(width: size, height: size)
                .foregroundStyle(.white)
                .contentShape(Circle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel("Send")
        .modifier(ComposerActionGlassModifier(
            id: id,
            namespace: namespace,
            tint: Color.orange.opacity(0.82),
            useGlass: useGlass
        ))
    }
}

private struct ComposerUnavailableVoiceButton: View {
    let size: CGFloat
    let useGlass: Bool
    let namespace: Namespace.ID
    let id: String

    var body: some View {
        Image(systemName: "mic.slash.fill")
            .font(.system(size: 15, weight: .semibold))
            .frame(width: size, height: size)
            .foregroundStyle(Color.secondary.opacity(0.68))
            .accessibilityLabel("Voice capture unavailable in simulator")
            .accessibilityHint("Use a physical iPhone for microphone transcription.")
            .modifier(ComposerActionGlassModifier(
                id: id,
                namespace: namespace,
                tint: Color(uiColor: .systemFill).opacity(0.36),
                useGlass: useGlass
            ))
            .allowsHitTesting(false)
    }
}

private struct VoiceRecordingPulse: View {
    let isActive: Bool
    @State private var pulseExpanded = false

    var body: some View {
        ZStack {
            Circle()
                .fill(isActive ? Color.orange.opacity(0.18) : Color(uiColor: .systemFill).opacity(0.42))
                .frame(width: 15, height: 15)

            Circle()
                .fill(isActive ? Color.orange : Color.secondary)
                .frame(width: 7, height: 7)
                .scaleEffect(pulseExpanded ? 1.24 : 0.82)
                .opacity(isActive ? 1.0 : 0.72)
                .animation(
                    .easeInOut(duration: 0.72).repeatForever(autoreverses: true),
                    value: pulseExpanded
                )
        }
        .onAppear {
            pulseExpanded = isActive
        }
        .onChange(of: isActive) { active in
            pulseExpanded = active
        }
    }
}

private struct ComposerActionGlassModifier: ViewModifier {
    let id: String
    let namespace: Namespace.ID
    let tint: Color
    let useGlass: Bool

    func body(content: Content) -> some View {
        if useGlass, #available(iOS 26.0, *) {
            content
                .glassEffect(
                    .regular
                        .tint(tint)
                        .interactive(),
                    in: .circle
                )
                .glassEffectID("composer-action-\(id)", in: namespace)
        } else {
            content
                .background(
                    Circle()
                        .fill(tint)
                )
                .overlay(
                    Circle()
                        .stroke(Color.white.opacity(0.08), lineWidth: 1)
                )
        }
    }
}

private struct SurfaceOrbGlassModifier: ViewModifier {
    let id: String
    let namespace: Namespace.ID
    let isActive: Bool
    let showsLabel: Bool
    let useGlass: Bool

    func body(content: Content) -> some View {
        if useGlass, #available(iOS 26.0, *) {
            if showsLabel {
                content
                    .padding(.horizontal, 8)
                    .glassEffect(
                        .regular
                            .tint(isActive ? Color.orange.opacity(0.34) : Color(uiColor: .systemBackground).opacity(0.08))
                            .interactive(),
                        in: .rect(cornerRadius: 18)
                    )
                    .glassEffectID("composer-surface-orb-\(id)", in: namespace)
            } else {
                content
                    .glassEffect(
                        .regular
                            .tint(isActive ? Color.orange.opacity(0.20) : Color(uiColor: .systemFill).opacity(0.14))
                            .interactive(),
                        in: .circle
                    )
                    .glassEffectID("composer-surface-orb-\(id)", in: namespace)
            }
        } else {
            content
                .background(
                    Capsule()
                        .fill(isActive ? Color.orange.opacity(0.14) : Color.clear)
                )
                .overlay {
                    Capsule()
                        .stroke(isActive ? Color.orange.opacity(0.22) : Color.clear, lineWidth: 1)
                }
        }
    }
}

private struct SurfaceHeaderBadge: Identifiable {
    let id: String
    let systemImage: String
    let count: Int?
    let tint: Color
    let accessibilityLabel: String
}

private struct SurfaceHeaderBadgeView: View {
    let badge: SurfaceHeaderBadge

    var body: some View {
        HStack(spacing: 3) {
            Image(systemName: badge.systemImage)
                .font(.caption2)
            if let count = badge.count {
                Text("\(count)")
                    .font(.caption2.weight(.semibold))
                    .monospacedDigit()
            }
        }
        .foregroundStyle(badge.tint)
        .padding(.horizontal, 5)
        .padding(.vertical, 2)
        .background(badge.tint.opacity(0.10), in: Capsule())
        .overlay(Capsule().stroke(badge.tint.opacity(0.16), lineWidth: 1))
        .accessibilityLabel(badge.count.map { "\(badge.accessibilityLabel): \($0)" } ?? badge.accessibilityLabel)
    }
}

private struct SurfaceNavigationScaffold<QuickActions: View, Content: View>: View {
    let surface: AppleSurface
    let roleLabel: String
    let subtitle: String
    @ObservedObject var store: VelClientStore
    let headerBadges: [SurfaceHeaderBadge]
    let quickActions: QuickActions
    let content: Content
    @State private var showsHeaderFade = false

    init(
        surface: AppleSurface,
        roleLabel: String,
        subtitle: String,
        store: VelClientStore,
        headerBadges: [SurfaceHeaderBadge] = [],
        @ViewBuilder quickActions: () -> QuickActions,
        @ViewBuilder content: () -> Content
    ) {
        self.surface = surface
        self.roleLabel = roleLabel
        self.subtitle = subtitle
        self.store = store
        self.headerBadges = headerBadges
        self.quickActions = quickActions()
        self.content = content()
    }

    var body: some View {
        content
            .background(velSurfaceBackground)
            .navigationTitle("")
            .navigationBarTitleDisplayMode(.inline)
            .safeAreaInset(edge: .top, spacing: 0) {
                SurfaceHeroHeader(
                    title: surface.title,
                    subtitle: subtitle,
                    roleLabel: roleLabel,
                    store: store,
                    headerBadges: headerBadges
                )
                .padding(.horizontal, 14)
                .padding(.top, 2)
                .padding(.bottom, 3)
                .overlay(alignment: .bottom) {
                    if showsHeaderFade {
                        SurfaceHeaderScrimBackground()
                            .transition(.opacity)
                    }
                }
            }
            .onPreferenceChange(SurfaceHeaderFadePreferenceKey.self) { value in
                guard showsHeaderFade != value else { return }
                showsHeaderFade = value
            }
            .onChange(of: surface) { _ in
                showsHeaderFade = false
            }
            .toolbar {
                ToolbarItemGroup(placement: .keyboard) {
                    Spacer()
                    Button("Done") {
                        dismissKeyboard()
                    }
                }
            }
            .toolbar(.hidden, for: .navigationBar)
    }
}

private struct SurfaceHeroHeader: View {
    let title: String
    let subtitle: String
    let roleLabel: String
    @ObservedObject var store: VelClientStore
    let headerBadges: [SurfaceHeaderBadge]

    var body: some View {
        HStack(spacing: 6) {
            Text("Vel")
                .font(.subheadline.weight(.semibold))
                .foregroundStyle(Color.orange)
            Text(title)
                .font(.subheadline.weight(.semibold))
                .foregroundStyle(.primary)
                .lineLimit(1)
                .minimumScaleFactor(0.82)
            Spacer(minLength: 0)
            if !headerBadges.isEmpty {
                HStack(spacing: 4) {
                    ForEach(headerBadges) { badge in
                        SurfaceHeaderBadgeView(badge: badge)
                    }
                    connectionBadge
                }
            } else {
                connectionBadge
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .frame(minHeight: 32)
        .padding(.horizontal, 2)
        .accessibilityElement(children: .combine)
    }

    private var connectionBadge: some View {
        let badge = SurfaceHeaderBadge(
            id: "connection",
            systemImage: store.isReachable ? "checkmark.circle.fill" : "exclamationmark.circle.fill",
            count: nil,
            tint: store.isReachable ? .green : .orange,
            accessibilityLabel: "\(store.isReachable ? "Connected" : "Cached") to \(connectedClientLabel)"
        )

        return Group {
            if #available(iOS 17.0, *) {
                SurfaceHeaderBadgeView(badge: badge)
                    .symbolEffect(.pulse, options: .repeating, value: store.isSyncing)
            } else {
                SurfaceHeaderBadgeView(badge: badge)
            }
        }
    }

    private var connectedClientLabel: String {
        if let authorityLabel = store.effectiveAuthorityLabel {
            return authorityLabel
        }
        return roleLabel
    }

}

private struct CaptureTab: View {
    @ObservedObject var store: VelClientStore
    @ObservedObject var voiceModel: VoiceCaptureModel
    @Binding var incomingSeed: CaptureDraftSeed?

    @State private var noteText = ""
    @State private var selectedPhotoItem: PhotosPickerItem?
    @State private var selectedPhotoData: Data?
    @State private var selectedPhotoSummary: String?
    @State private var seededVoiceTranscript: String?
    @State private var includeVoiceContext = true
    @State private var includeContextSnapshot = true
    @State private var includeEmbeddedPhotoData = true
    @State private var embeddedPhotoData: Data?
    @State private var embeddedPhotoSummary: String?
    @State private var embeddedPhotoWarning: String?
    @State private var statusMessage: String?
    @State private var photoLoadError: String?

    private var trimmedNote: String {
        noteText.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private var availableVoiceTranscript: String? {
        let seeded = seededVoiceTranscript?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        if !seeded.isEmpty {
            return seeded
        }
        let current = voiceModel.transcript.trimmingCharacters(in: .whitespacesAndNewlines)
        if !current.isEmpty {
            return current
        }
        if let latest = voiceModel.history.first?.transcript.trimmingCharacters(in: .whitespacesAndNewlines), !latest.isEmpty {
            return latest
        }
        return nil
    }

    private var hasContextSnapshotContent: Bool {
        if store.context?.context != nil {
            return true
        }
        return !store.nudges.isEmpty || !store.commitments.isEmpty
    }

    private var hasDraftContent: Bool {
        !trimmedNote.isEmpty
            || selectedPhotoData != nil
            || (includeVoiceContext && availableVoiceTranscript != nil)
            || (includeContextSnapshot && hasContextSnapshotContent)
    }

    private var payloadPreview: String {
        buildMultimodalPayload(
            note: trimmedNote,
            voiceTranscript: includeVoiceContext ? availableVoiceTranscript : nil,
            photoData: selectedPhotoData,
            photoSummary: selectedPhotoSummary,
            embeddedPhotoData: includeEmbeddedPhotoData ? embeddedPhotoData : nil,
            includeContextSnapshot: includeContextSnapshot,
            includeBinaryData: false
        )
    }

    private var estimatedPayloadBytes: Int {
        var total = payloadPreview.lengthOfBytes(using: .utf8)
        if includeEmbeddedPhotoData, let embeddedPhotoData {
            total += estimatedBase64Length(for: embeddedPhotoData.count)
        }
        return total
    }

    var body: some View {
        List {
            Section("Draft inputs") {
                PhotosPicker(
                    selection: $selectedPhotoItem,
                    matching: .images,
                    photoLibrary: .shared()
                ) {
                    Label(
                        selectedPhotoData == nil ? "Select photo" : "Replace photo",
                        systemImage: "photo.on.rectangle.angled"
                    )
                }
                .velActionButtonStyle()

                if let photoLoadError, !photoLoadError.isEmpty {
                    Text(photoLoadError)
                        .font(.caption2)
                        .foregroundStyle(.red)
                }

                TextField("Add note or context", text: $noteText, axis: .vertical)
                    .textInputAutocapitalization(.sentences)

                if let transcript = availableVoiceTranscript {
                    Toggle("Include voice transcript context", isOn: $includeVoiceContext)
                    Text(transcript)
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                        .lineLimit(3)
                } else {
                    Text("No voice transcript available yet. Use Voice tab to record one.")
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                }

                Toggle("Include current context snapshot", isOn: $includeContextSnapshot)
                    .disabled(!hasContextSnapshotContent)
                if includeContextSnapshot {
                    Text(contextSnapshotPreview())
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                        .lineLimit(4)
                }
            }

            Section("Photo preview") {
                if let data = selectedPhotoData {
#if canImport(UIKit)
                    if let image = UIImage(data: data) {
                        Image(uiImage: image)
                            .resizable()
                            .scaledToFit()
                            .frame(maxHeight: 220)
                            .clipShape(RoundedRectangle(cornerRadius: 10))
                    } else {
                        Text("Image preview unavailable.")
                            .font(.caption2)
                            .foregroundStyle(.secondary)
                    }
#else
                    Text("Image preview is unavailable on this platform.")
                        .font(.caption2)
                        .foregroundStyle(.secondary)
#endif
                    if let summary = selectedPhotoSummary {
                        Text(summary)
                            .font(.caption2)
                            .foregroundStyle(.secondary)
                    }

                    Toggle("Embed compressed photo bytes", isOn: $includeEmbeddedPhotoData)
                        .disabled(embeddedPhotoData == nil)

                    if let embeddedPhotoSummary, !embeddedPhotoSummary.isEmpty {
                        Text(embeddedPhotoSummary)
                            .font(.caption2)
                            .foregroundStyle(.secondary)
                    }
                    if let embeddedPhotoWarning, !embeddedPhotoWarning.isEmpty {
                        Text(embeddedPhotoWarning)
                            .font(.caption2)
                            .foregroundStyle(.orange)
                    }
                } else {
                    Text("No photo selected.")
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                }
            }

            Section("Payload preview") {
                Text(payloadPreview)
                    .font(.caption2)
                    .foregroundStyle(.secondary)
                    .textSelection(.enabled)

                Text("Estimated payload size: \(ByteCountFormatter.string(fromByteCount: Int64(estimatedPayloadBytes), countStyle: .file))")
                    .font(.caption2)
                    .foregroundStyle(.tertiary)
            }

            Section("Save") {
                Button("Save multimodal capture") {
                    saveCapture()
                }
                .velProminentActionButtonStyle()
                .disabled(!hasDraftContent)

                Button("Clear draft", role: .destructive) {
                    clearDraft()
                }
                .velActionButtonStyle()
                .disabled(!hasDraftContent && selectedPhotoData == nil)

                if let statusMessage, !statusMessage.isEmpty {
                    Text(statusMessage)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
            }
        }
        .velCompactListStyle()
        .onChange(of: selectedPhotoItem) { item in
            Task { await loadPhoto(from: item) }
        }
        .onAppear {
            applyIncomingSeedIfNeeded()
        }
        .onChange(of: incomingSeed?.id) { _ in
            applyIncomingSeedIfNeeded()
        }
    }

    @MainActor
    private func loadPhoto(from item: PhotosPickerItem?) async {
        guard let item else {
            selectedPhotoData = nil
            selectedPhotoSummary = nil
            embeddedPhotoData = nil
            embeddedPhotoSummary = nil
            embeddedPhotoWarning = nil
            includeEmbeddedPhotoData = true
            photoLoadError = nil
            return
        }

        do {
            guard let data = try await item.loadTransferable(type: Data.self) else {
                selectedPhotoData = nil
                selectedPhotoSummary = nil
                photoLoadError = "Could not load selected photo."
                return
            }
            selectedPhotoData = data
            selectedPhotoSummary = summarizePhoto(data: data)
            prepareEmbeddedPhoto(data: data)
            photoLoadError = nil
        } catch {
            selectedPhotoData = nil
            selectedPhotoSummary = nil
            embeddedPhotoData = nil
            embeddedPhotoSummary = nil
            embeddedPhotoWarning = nil
            photoLoadError = "Photo import failed: \(error.localizedDescription)"
        }
    }

    private func prepareEmbeddedPhoto(data: Data) {
#if canImport(UIKit)
        guard let image = UIImage(data: data) else {
            embeddedPhotoData = nil
            embeddedPhotoSummary = nil
            embeddedPhotoWarning = "Could not decode image for inline payload encoding."
            includeEmbeddedPhotoData = false
            return
        }

        let maxBytes = 900_000
        let qualities: [CGFloat] = [0.82, 0.70, 0.58, 0.46, 0.34]
        for quality in qualities {
            guard let jpeg = image.jpegData(compressionQuality: quality) else { continue }
            guard jpeg.count <= maxBytes else { continue }
            embeddedPhotoData = jpeg
            includeEmbeddedPhotoData = true
            embeddedPhotoSummary = "Inline JPEG payload: \(ByteCountFormatter.string(fromByteCount: Int64(jpeg.count), countStyle: .file)) (quality \(Int(quality * 100))%)."
            embeddedPhotoWarning = nil
            return
        }

        embeddedPhotoData = nil
        embeddedPhotoSummary = nil
        includeEmbeddedPhotoData = false
        embeddedPhotoWarning = "Photo is too large for inline payload. Capture will include metadata only."
#else
        embeddedPhotoData = nil
        embeddedPhotoSummary = nil
        embeddedPhotoWarning = nil
        includeEmbeddedPhotoData = false
#endif
    }

    private func summarizePhoto(data: Data) -> String {
        let bytes = ByteCountFormatter.string(fromByteCount: Int64(data.count), countStyle: .file)
#if canImport(UIKit)
        if let image = UIImage(data: data) {
            let width = Int(image.size.width * image.scale)
            let height = Int(image.size.height * image.scale)
            return "\(width)x\(height) px · \(bytes)"
        }
#endif
        return bytes
    }

    private func saveCapture() {
        let transcript = includeVoiceContext ? availableVoiceTranscript : nil
        let payload = buildMultimodalPayload(
            note: trimmedNote,
            voiceTranscript: transcript,
            photoData: selectedPhotoData,
            photoSummary: selectedPhotoSummary,
            embeddedPhotoData: includeEmbeddedPhotoData ? embeddedPhotoData : nil,
            includeContextSnapshot: includeContextSnapshot,
            includeBinaryData: true
        )

        Task {
            await store.createCapture(
                text: payload,
                type: "multimodal_note",
                source: "apple_ios_multimodal"
            )

            if store.isReachable {
                statusMessage = "Multimodal capture submitted."
            } else {
                statusMessage = "Multimodal capture queued for sync."
            }
            clearDraft(keepStatus: true)
        }
    }

    private func clearDraft(keepStatus: Bool = false) {
        noteText = ""
        selectedPhotoItem = nil
        selectedPhotoData = nil
        selectedPhotoSummary = nil
        seededVoiceTranscript = nil
        embeddedPhotoData = nil
        embeddedPhotoSummary = nil
        embeddedPhotoWarning = nil
        includeEmbeddedPhotoData = true
        photoLoadError = nil
        includeVoiceContext = true
        includeContextSnapshot = true
        if !keepStatus {
            statusMessage = nil
        }
    }

    private func buildMultimodalPayload(
        note: String,
        voiceTranscript: String?,
        photoData: Data?,
        photoSummary: String?,
        embeddedPhotoData: Data?,
        includeContextSnapshot: Bool,
        includeBinaryData: Bool
    ) -> String {
        var lines: [String] = [
            "multimodal_capture:",
            "captured_at: \(iso8601Now())",
            "client_surface: ios_capture_tab"
        ]

        if let photoData {
            lines.append("image_size_bytes: \(photoData.count)")
        }
        if let photoSummary, !photoSummary.isEmpty {
            lines.append("image_summary: \(photoSummary)")
        }
        if let embeddedPhotoData {
            lines.append("image_payload_format: jpeg_base64")
            lines.append("image_payload_bytes: \(embeddedPhotoData.count)")
            if includeBinaryData {
                lines.append("image_payload_base64: \(embeddedPhotoData.base64EncodedString())")
            } else {
                lines.append("image_payload_base64: <omitted in preview>")
            }
        }

        if includeContextSnapshot {
            appendContextSnapshotLines(to: &lines)
        }

        if let voiceTranscript, !voiceTranscript.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            lines.append("")
            lines.append("voice_transcript:")
            lines.append(voiceTranscript)
        }

        if !note.isEmpty {
            lines.append("")
            lines.append("note:")
            lines.append(note)
        }

        return lines.joined(separator: "\n")
    }

    private func appendContextSnapshotLines(to lines: inout [String]) {
        lines.append("")
        lines.append("context_snapshot:")

        guard let context = store.context?.context else {
            lines.append("context_unavailable: true")
            return
        }

        if let mode = context.mode, !mode.isEmpty {
            lines.append("mode: \(mode)")
        }
        if let morning = context.morning_state, !morning.isEmpty {
            lines.append("morning_state: \(morning)")
        }
        if let meds = context.meds_status, !meds.isEmpty {
            lines.append("meds_status: \(meds)")
        }
        if let attention = context.attention_state, !attention.isEmpty {
            lines.append("attention_state: \(attention)")
        }
        if let drift = context.drift_type, !drift.isEmpty {
            lines.append("drift_type: \(drift)")
        }
        if let prep = context.prep_window_active {
            lines.append("prep_window_active: \(prep)")
        }
        if let commute = context.commute_window_active {
            lines.append("commute_window_active: \(commute)")
        }
        if let leaveBy = context.leave_by_ts {
            lines.append("leave_by: \(formatUnix(leaveBy))")
        }
        if let nextEvent = context.next_event_start_ts {
            lines.append("next_event_start: \(formatUnix(nextEvent))")
        }

        let activeNudges = store.nudges.filter { $0.state == "active" || $0.state == "snoozed" }
        lines.append("active_nudges_count: \(activeNudges.count)")
        if let topNudge = activeNudges.first {
            lines.append("top_nudge_message: \(topNudge.message)")
        }

        if let nextCommitment = resolveNextCommitment(preferredID: context.next_commitment_id) {
            lines.append("next_commitment_text: \(nextCommitment.text)")
            if let dueAt = nextCommitment.due_at {
                lines.append("next_commitment_due: \(formatUnix(dueAt))")
            }
        }
    }

    private func resolveNextCommitment(preferredID: String?) -> CommitmentData? {
        let open = store.commitments.filter { $0.status == "open" }
        if let preferredID, let matched = open.first(where: { $0.id == preferredID }) {
            return matched
        }
        return open.sorted { lhs, rhs in
            switch (lhs.due_at, rhs.due_at) {
            case let (l?, r?):
                return l < r
            case (.some, .none):
                return true
            case (.none, .some):
                return false
            case (.none, .none):
                return lhs.text < rhs.text
            }
        }.first
    }

    private func contextSnapshotPreview() -> String {
        guard let context = store.context?.context else {
            return "Context is not cached yet. Refresh when Vel is reachable."
        }
        var parts: [String] = []
        if let mode = context.mode, !mode.isEmpty {
            parts.append("Mode \(mode)")
        }
        if let morning = context.morning_state, !morning.isEmpty {
            parts.append("Morning \(morning)")
        }
        if let meds = context.meds_status, !meds.isEmpty {
            parts.append("Meds \(meds)")
        }
        if context.prep_window_active == true {
            parts.append("Prep active")
        }
        if context.commute_window_active == true {
            parts.append("Commute active")
        }
        if let topNudge = store.nudges.first(where: { $0.state == "active" || $0.state == "snoozed" }) {
            parts.append("Top nudge: \(topNudge.message)")
        }
        if let nextCommitment = resolveNextCommitment(preferredID: context.next_commitment_id) {
            parts.append("Next: \(nextCommitment.text)")
        }
        if parts.isEmpty {
            return "Context snapshot will include whatever fields are currently available."
        }
        return parts.joined(separator: " • ")
    }

    private func estimatedBase64Length(for byteCount: Int) -> Int {
        ((byteCount + 2) / 3) * 4
    }

    private func applyIncomingSeedIfNeeded() {
        guard let incomingSeed else { return }
        let transcript = incomingSeed.transcript.trimmingCharacters(in: .whitespacesAndNewlines)
        let note = incomingSeed.note.trimmingCharacters(in: .whitespacesAndNewlines)

        if !transcript.isEmpty {
            seededVoiceTranscript = transcript
            includeVoiceContext = true
        }

        if !note.isEmpty {
            if trimmedNote.isEmpty {
                noteText = note
            } else {
                noteText = "\(trimmedNote)\n\(note)"
            }
        }

        statusMessage = "Draft seeded from voice transcript."
        self.incomingSeed = nil
    }

    private func iso8601Now() -> String {
        ISO8601DateFormatter().string(from: Date())
    }
}

private struct VoiceTab: View {
    @ObservedObject var store: VelClientStore
    @ObservedObject var voiceModel: VoiceCaptureModel
    let onOpenCaptureComposer: (String) -> Void
    @State private var dailyLoopResponseText = ""
    @State private var dailyLoopStatusMessage: String?

    private var activeDailyLoop: DailyLoopSessionData? {
        store.standupDailyLoop ?? store.morningDailyLoop
    }

    var body: some View {
        List {
            Section("Permissions") {
                PermissionRow(label: "Speech recognition", state: voiceModel.speechPermission)
                PermissionRow(label: "Microphone", state: voiceModel.microphonePermission)

                Button("Request permissions") {
                    Task { await voiceModel.requestPermissions() }
                }
                .velActionButtonStyle()
            }

            Section("Record") {
                Button {
                    Task { await voiceModel.toggleRecording(using: store) }
                } label: {
                    Label(
                        voiceModel.isRecording ? "Stop recording" : "Start recording",
                        systemImage: voiceModel.isRecording ? "stop.circle.fill" : "mic.circle.fill"
                    )
                    .font(.headline)
                    .foregroundStyle(voiceModel.isRecording ? .red : .accentColor)
                }
                .buttonStyle(.plain)

                if voiceModel.hasTranscript {
                    VStack(alignment: .leading, spacing: 8) {
                        Text("Transcript")
                            .font(.caption2)
                            .foregroundStyle(.secondary)

                        TextEditor(
                            text: Binding(
                                get: { voiceModel.transcript },
                                set: { voiceModel.updateTranscript($0) }
                            )
                        )
                        .frame(minHeight: 110)

                        HStack {
                            Button("Clear transcript") {
                                voiceModel.clearTranscript()
                            }
                            .velActionButtonStyle()

                            Spacer()

                            Text("\(voiceModel.transcript.count) chars")
                                .font(.caption2)
                                .foregroundStyle(.tertiary)
                        }
                    }
                } else {
                    Text("Tap to record a quick thought or command fragment.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }

                if let message = voiceModel.errorMessage, !message.isEmpty {
                    Text(message)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
            }

            Section("Suggested action") {
                HStack {
                    Text("Recommendation")
                    Spacer()
                    Text(voiceModel.suggestedIntent.displayLabel)
                        .font(.caption)
                        .padding(.horizontal, 8)
                        .padding(.vertical, 3)
                        .background(Color.secondary.opacity(0.15))
                        .clipShape(Capsule())
                }

                if voiceModel.suggestedIntent.requiresNudgeTarget || voiceModel.suggestedIntent.requiresCommitmentTarget || voiceModel.suggestedIntent.requiresOverdueTarget {
                    Text(voiceModel.targetHint(from: store.nudges, commitments: store.commitments))
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                }

                Button(voiceModel.suggestedIntent.submitButtonLabel) {
                    Task { await voiceModel.submitSuggested(using: store) }
                }
                .velProminentActionButtonStyle()
                .disabled(!voiceModel.hasTranscript)

                HStack {
                    Button("Save as capture") {
                        Task { await voiceModel.submitAsCapture(using: store) }
                    }
                    .velActionButtonStyle()
                    .disabled(!voiceModel.hasTranscript)

                    Button("Create commitment") {
                        Task { await voiceModel.submitAsCommitment(using: store) }
                    }
                    .velActionButtonStyle()
                    .disabled(!voiceModel.hasTranscript)
                }

                Text("Voice submissions preserve transcript provenance, defer shared product behavior to the backend Apple route, and keep longer follow-up in Threads.")
                    .font(.caption2)
                    .foregroundStyle(.tertiary)

                Button("Open multimodal composer") {
                    onOpenCaptureComposer(voiceModel.transcript)
                }
                .velActionButtonStyle()
                .disabled(!voiceModel.hasTranscript)
            }

            Section("Quick commands") {
                ForEach(VoiceCommandExample.defaults) { example in
                    Button(example.label) {
                        voiceModel.applyCommandExample(example.command)
                    }
                    .velActionButtonStyle()

                    Text(example.command)
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                }
            }

            Section("Daily loop") {
                if let session = activeDailyLoop {
                    VStack(alignment: .leading, spacing: 10) {
                        Text(session.phase == .morningOverview ? "Morning overview" : "Standup")
                            .font(.headline)
                        Text(session.status.rawValue.replacingOccurrences(of: "_", with: " "))
                            .font(.caption)
                            .foregroundStyle(.secondary)

                        if session.state.phase == .morningOverview {
                            if let snapshot = session.state.snapshot, !snapshot.isEmpty {
                                Text(snapshot)
                                    .font(.subheadline)
                            }
                            ForEach(session.state.friction_callouts, id: \.label) { callout in
                                Text("\(callout.label): \(callout.detail)")
                                    .font(.caption)
                                    .foregroundStyle(.secondary)
                            }
                        } else {
                            if session.state.commitments.isEmpty {
                                Text("No commitments are locked yet.")
                                    .font(.caption)
                                    .foregroundStyle(.secondary)
                            } else {
                                ForEach(session.state.commitments, id: \.title) { commitment in
                                    Text("\(commitment.bucket.rawValue.uppercased()) · \(commitment.title)")
                                        .font(.caption)
                                }
                            }
                        }

                        if let prompt = session.current_prompt {
                            Text(prompt.text)
                                .font(.subheadline)
                            TextField("Short response", text: $dailyLoopResponseText, axis: .vertical)
                                .textInputAutocapitalization(.sentences)

                            HStack {
                                Button("Submit response") {
                                    Task { await submitDailyLoopTurn(action: .submit) }
                                }
                                .buttonStyle(.borderedProminent)
                                .disabled(dailyLoopResponseText.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)

                                Button("Skip") {
                                    Task { await submitDailyLoopTurn(action: .skip) }
                                }
                                .buttonStyle(.bordered)
                            }
                        }
                    }
                } else {
                    VStack(alignment: .leading, spacing: 10) {
                        Text("Use the backend daily loop for the bounded morning and standup flow.")
                            .font(.caption)
                            .foregroundStyle(.secondary)

                        HStack {
                            Button("Start morning") {
                                Task { await startDailyLoop(.morningOverview) }
                            }
                            .buttonStyle(.borderedProminent)

                            Button("Start standup") {
                                Task { await startDailyLoop(.standup) }
                            }
                            .buttonStyle(.bordered)
                        }
                    }
                }

                if let message = dailyLoopStatusMessage, !message.isEmpty {
                    Text(message)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
            }

            Section("Response") {
                if let response = voiceModel.latestResponse {
                    Text(response.summary)
                        .font(.body)
                    if let detail = response.detail, !detail.isEmpty {
                        Text(detail)
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                    Button("Speak response") {
                        Task { await voiceModel.speakLatestResponse(using: store) }
                    }
                    .velActionButtonStyle()

                    if voiceModel.isAssistantPlaybackActive {
                        Button("Stop response") {
                            Task { await voiceModel.cancelAssistantPlayback(using: store) }
                        }
                        .velActionButtonStyle()
                    }
                } else {
                    Text("Run a voice query like “what matters right now?” or “give me a behavior summary” for a backend-owned reply.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
            }

            Section("Recent voice entries") {
                if voiceModel.history.isEmpty {
                    Text("No voice entries yet.")
                        .foregroundStyle(.secondary)
                }

                ForEach(voiceModel.history.prefix(12)) { entry in
                    VStack(alignment: .leading, spacing: 4) {
                        HStack {
                            Text(formatDate(entry.createdAt))
                                .font(.caption2)
                                .foregroundStyle(.secondary)
                            Spacer()
                            Text(entry.status)
                                .font(.caption2)
                                .foregroundStyle(.secondary)
                        }
                        Text(entry.transcript)
                            .font(.subheadline)
                            .lineLimit(3)
                        Text("Suggested: \(entry.suggestedIntent.displayLabel)")
                            .font(.caption2)
                            .foregroundStyle(.tertiary)

                        Button("Use In Capture Tab") {
                            onOpenCaptureComposer(entry.transcript)
                        }
                        .velActionButtonStyle()
                    }
                    .padding(.vertical, 4)
                }
            }
        }
        .velCompactListStyle()
        .onChange(of: activeDailyLoop?.id) { _ in
            dailyLoopResponseText = ""
        }
    }

    private func startDailyLoop(_ phase: DailyLoopPhaseData) async {
        guard store.isReachable else {
            dailyLoopStatusMessage = "Reconnect to Vel to start the backend daily loop. Offline mode only shows cached session state."
            return
        }

        do {
            _ = try await store.client.startDailyLoopSession(
                DailyLoopStartRequestData(
                    phase: phase,
                    session_date: sessionDateForApple(),
                    start: DailyLoopStartMetadataData(source: .manual, surface: .appleVoice)
                )
            )
            await store.refresh()
            dailyLoopStatusMessage = phase == .morningOverview
                ? "Morning overview started."
                : "Standup started."
            dailyLoopResponseText = ""
        } catch {
            dailyLoopStatusMessage = "Could not start the daily loop. \(error.localizedDescription)"
        }
    }

    private func submitDailyLoopTurn(action: DailyLoopTurnActionData) async {
        guard let session = activeDailyLoop else { return }
        guard store.isReachable else {
            dailyLoopStatusMessage = "Reconnect to Vel to continue the backend daily loop. Offline mode does not invent new prompts or commitments."
            return
        }

        do {
            _ = try await store.client.submitDailyLoopTurn(
                sessionID: session.id,
                action: action,
                responseText: action == .submit
                    ? dailyLoopResponseText.trimmingCharacters(in: .whitespacesAndNewlines)
                    : nil
            )
            await store.refresh()
            dailyLoopStatusMessage = action == .submit
                ? "Daily loop response saved."
                : "Daily loop advanced."
            dailyLoopResponseText = ""
        } catch {
            dailyLoopStatusMessage = "Could not continue the daily loop. \(error.localizedDescription)"
        }
    }
}

private struct SettingsTab: View {
    let appEnvironment: VelAppEnvironment
    @ObservedObject var store: VelClientStore
    let initialSection: SystemLaunchSection
    @Environment(\.horizontalSizeClass) private var horizontalSizeClass
    @Environment(\.openURL) private var openURL
    @State private var baseURLOverride = SettingsTab.initialBaseURLOverride()
    @State private var operatorToken = UserDefaults.standard.string(forKey: "vel_operator_token") ?? ""
    @State private var pairingReadContext = true
    @State private var pairingWriteSafeActions = true
    @State private var pairingExecuteRepoTasks = false
    @State private var selectedDiscoveredNodeID: String?
    @State private var pairingToken: PairingTokenData?
    @State private var pairingCodeInput = ""
    @State private var pairingFeedback: String?
    @State private var isIssuingPairingToken = false
    @State private var isRedeemingPairingToken = false
    @State private var unpairingNodeID: String?
    @State private var confirmUnpairNodeID: String?
    @State private var linkedPermissionDrafts: [String: LinkScopeData] = [:]
    @State private var connectInstanceID = ""
    @State private var connectInput = ""
    @State private var connectStatusMessage: String?
    @State private var connectEvents: [ConnectRunEventData] = []
    @State private var connectStreaming = false
    @State private var connectStreamTask: Task<Void, Never>?
    @State private var resolvingConnectInstance = false
    @State private var connectRecentInstances: [ConnectInstanceData] = []
    @State private var selectedConnectRecentID: String = ""
    @State private var selectedSystemSection: AppleSystemSection = .overview
    @State private var selectedSystemSubsection: AppleSystemSubsection = .trust
    @State private var integrationActionMessage: String?
    @State private var integrationActionBusyID: String?
    @State private var llmHealthMessages: [String: String] = [:]
    @State private var wakeAlarmDate = VelWakeAlarmStore.defaultWakeDate()
    @State private var wakeAlarmRecords: [VelWakeAlarmRecord] = VelWakeAlarmStore.load()
    @State private var sleepActionMessage: String?
    @State private var sleepActionBusy = false

    private var systemProjects: [ProjectRecordData] {
        if let clusterProjects = store.clusterBootstrap?.projects, !clusterProjects.isEmpty {
            return clusterProjects
        }
        return store.projects
    }

    private var pendingUnpairNode: LinkedNodeData? {
        guard let confirmUnpairNodeID else { return nil }
        return store.linkedNodes.first(where: { $0.node_id == confirmUnpairNodeID })
    }

    private var advertisedCapabilities: [String] {
        (store.clusterBootstrap?.capabilities ?? [])
            .filter { !$0.isEmpty }
            .sorted()
    }

    private var llmProfiles: [AppleLlmProfileSettingsData] {
        store.operatorSettings?.llm?.profiles ?? []
    }

    private static func initialBaseURLOverride() -> String {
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
        return ""
    }

    var body: some View {
        GeometryReader { geometry in
            if usesWideSystemLayout(in: geometry.size.width) {
                HStack(spacing: 8) {
                    systemSidebar
                        .frame(width: min(max(250, geometry.size.width * 0.28), 320))
                    systemDetailList(compact: false)
                }
                .padding(.horizontal, 10)
                .padding(.top, 8)
                .background(Color(uiColor: .systemGroupedBackground))
            } else {
                systemDetailList(compact: true)
            }
        }
        .onAppear {
            syncSelectionFromInitialSection()
            if selectedDiscoveredNodeID == nil {
                selectedDiscoveredNodeID = store.discoveredWorkers.first?.node_id
            }
        }
        .task {
            await reconcileWakeAlarmRecords()
        }
        .onChange(of: initialSection) { _ in
            syncSelectionFromInitialSection()
        }
        .onChange(of: selectedSystemSection) { section in
            if selectedSystemSubsection.section != section {
                selectedSystemSubsection = section.subsections.first ?? selectedSystemSubsection
            }
        }
        .onChange(of: store.discoveredWorkers.map(\.node_id)) { nodeIDs in
            if !nodeIDs.contains(selectedDiscoveredNodeID ?? "") {
                selectedDiscoveredNodeID = nodeIDs.first
            }
        }
        .onDisappear {
            connectStreamTask?.cancel()
            connectStreamTask = nil
            connectStreaming = false
        }
        .confirmationDialog(
            "Unpair linked node?",
            isPresented: Binding(
                get: { confirmUnpairNodeID != nil },
                set: { isPresented in
                    if !isPresented {
                        confirmUnpairNodeID = nil
                    }
                }
            ),
            titleVisibility: .visible
        ) {
            if let node = pendingUnpairNode {
                Button("Unpair \(node.node_display_name)", role: .destructive) {
                    Task { await unpair(node) }
                }
                .disabled(unpairingNodeID == node.node_id)
            }
            Button("Cancel", role: .cancel) {
                confirmUnpairNodeID = nil
            }
        } message: {
            Text("This removes the companion trust link. Reconnecting will require pairing again.")
        }
    }

    private func usesWideSystemLayout(in width: CGFloat) -> Bool {
        horizontalSizeClass == .regular || width >= 900
    }

    private func syncSelectionFromInitialSection() {
        let subsection = AppleSystemSubsection.initialSelection(for: initialSection)
        selectedSystemSection = subsection.section
        selectedSystemSubsection = subsection
    }

    private var systemHeader: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Label(selectedSystemSubsection.title, systemImage: selectedSystemSection.systemImage)
                    .font(.headline)
                Spacer()
                systemStatusPill
            }

            HStack(spacing: 6) {
                systemMetricPill("Route", value: store.activeTransport ?? "cache")
                systemMetricPill("Queue", value: "\(store.pendingActionCount)")
                systemMetricPill("Links", value: "\(store.linkedNodes.count)")
            }
        }
        .padding(.vertical, 6)
    }

    private var systemConnectionLabel: String {
        let state = store.isReachable ? "Live" : "Cached"
        guard let authority = store.effectiveAuthorityLabel else {
            return state
        }
        return "\(state) · \(authority)"
    }

    private var systemStatusPill: some View {
        Label(systemConnectionLabel, systemImage: store.isReachable ? "checkmark.circle.fill" : "wifi.exclamationmark")
            .font(.caption.weight(.semibold))
            .foregroundStyle(store.isReachable ? .green : .secondary)
            .padding(.horizontal, 9)
            .padding(.vertical, 5)
            .background(Color.primary.opacity(0.07), in: Capsule())
    }

    private var systemStatusDot: some View {
        Circle()
            .fill(store.isReachable ? Color.green : Color.secondary)
            .frame(width: 9, height: 9)
            .accessibilityLabel(store.isReachable ? "Connected" : "Cached")
    }

    private func systemMetricPill(_ label: String, value: String) -> some View {
        HStack(spacing: 4) {
            Text(label)
                .foregroundStyle(.secondary)
            Text(value)
                .foregroundStyle(.primary)
                .lineLimit(1)
                .minimumScaleFactor(0.76)
        }
        .font(.caption2.weight(.semibold))
        .padding(.horizontal, 8)
        .padding(.vertical, 5)
        .background(Color.primary.opacity(0.055), in: Capsule())
    }

    private func systemDetailList(compact: Bool) -> some View {
        List {
            Section {
                systemHeader
            }

            systemCompactNavigationSection

            systemDetailContent
        }
        .velCompactListStyle()
    }

    private var systemSidebar: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 12) {
                HStack {
                    Text("System")
                        .font(.title3.weight(.bold))
                    Spacer()
                    systemStatusDot
                }

                ForEach(AppleSystemSection.allCases) { section in
                    VStack(alignment: .leading, spacing: 6) {
                        Button {
                            withAnimation(.easeInOut(duration: 0.2)) {
                                selectedSystemSection = section
                                selectedSystemSubsection = section.subsections.first ?? selectedSystemSubsection
                            }
                        } label: {
                            HStack(spacing: 8) {
                                Image(systemName: section.systemImage)
                                Text(section.title)
                                    .font(.subheadline.weight(.semibold))
                                Spacer()
                            }
                            .padding(.horizontal, 10)
                            .padding(.vertical, 9)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .background(
                                selectedSystemSection == section
                                    ? Color.orange.opacity(0.12)
                                    : Color(uiColor: .secondarySystemGroupedBackground),
                                in: RoundedRectangle(cornerRadius: 12, style: .continuous)
                            )
                        }
                        .buttonStyle(.plain)

                        VStack(alignment: .leading, spacing: 6) {
                            ForEach(section.subsections) { subsection in
                                Button {
                                    withAnimation(.easeInOut(duration: 0.2)) {
                                        selectedSystemSection = section
                                        selectedSystemSubsection = subsection
                                    }
                                } label: {
                                    HStack {
                                        Text(subsection.title)
                                            .font(.caption.weight(selectedSystemSubsection == subsection ? .semibold : .regular))
                                            .lineLimit(1)
                                        Spacer()
                                        if selectedSystemSubsection == subsection {
                                            Image(systemName: "checkmark")
                                                .font(.caption2.weight(.bold))
                                                .foregroundStyle(.orange)
                                        }
                                    }
                                    .padding(.horizontal, 10)
                                    .padding(.vertical, 8)
                                    .background(
                                        selectedSystemSubsection == subsection
                                            ? Color.orange.opacity(0.10)
                                            : Color.clear,
                                        in: RoundedRectangle(cornerRadius: 10, style: .continuous)
                                    )
                                }
                                .buttonStyle(.plain)
                            }
                        }
                        .padding(.leading, 8)
                    }
                }
            }
            .padding(16)
        }
        .background(Color(uiColor: .systemGroupedBackground))
    }

    private var systemCompactNavigationSection: some View {
        Section {
            Picker("System group", selection: $selectedSystemSection) {
                ForEach(AppleSystemSection.allCases) { section in
                    Label(section.title, systemImage: section.systemImage)
                        .tag(section)
                }
            }
            .pickerStyle(.menu)
            .accessibilityLabel("System group")

            Picker("System section", selection: $selectedSystemSubsection) {
                ForEach(selectedSystemSection.subsections) { subsection in
                    Text(subsection.title)
                        .tag(subsection)
                }
            }
            .pickerStyle(.menu)
            .accessibilityLabel("System section")

            DisclosureGroup {
                VStack(alignment: .leading, spacing: 8) {
                    ForEach(AppleSystemSection.allCases) { section in
                        Button {
                            withAnimation(.easeInOut(duration: 0.18)) {
                                selectedSystemSection = section
                                selectedSystemSubsection = section.subsections.first ?? selectedSystemSubsection
                            }
                        } label: {
                            systemNavigationRow(
                                title: section.title,
                                systemImage: section.systemImage,
                                isSelected: selectedSystemSection == section
                            )
                        }
                        .buttonStyle(.plain)
                    }
                }
                .padding(.vertical, 2)
            } label: {
                Label("All groups", systemImage: "sidebar.left")
                    .font(.caption.weight(.semibold))
            }

            DisclosureGroup {
                VStack(alignment: .leading, spacing: 8) {
                    ForEach(selectedSystemSection.subsections) { subsection in
                        Button {
                            withAnimation(.easeInOut(duration: 0.18)) {
                                selectedSystemSubsection = subsection
                            }
                        } label: {
                            systemNavigationRow(
                                title: subsection.title,
                                systemImage: nil,
                                isSelected: selectedSystemSubsection == subsection
                            )
                        }
                        .buttonStyle(.plain)
                    }
                }
                .padding(.vertical, 2)
            } label: {
                Label("Sections", systemImage: "list.bullet")
                    .font(.caption.weight(.semibold))
            }
        }
    }

    private func systemNavigationRow(title: String, systemImage: String?, isSelected: Bool) -> some View {
        HStack(spacing: 8) {
            if let systemImage {
                Image(systemName: systemImage)
                    .font(.caption.weight(.semibold))
                    .frame(width: 18)
            }
            Text(title)
                .font(.subheadline.weight(isSelected ? .semibold : .regular))
            Spacer()
            if isSelected {
                Image(systemName: "checkmark")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(.orange)
            }
        }
        .foregroundStyle(isSelected ? Color.orange : .primary)
        .padding(.horizontal, 10)
        .padding(.vertical, 9)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(
            isSelected ? Color.orange.opacity(0.10) : Color.primary.opacity(0.045),
            in: RoundedRectangle(cornerRadius: 10, style: .continuous)
        )
    }

    @ViewBuilder
    private var systemDetailContent: some View {
        switch selectedSystemSubsection {
        case .coreSettings:
            overviewStatusSection
            endpointOverrideSection
            operatorAuthSection
        case .pairing:
            linkingSection
            linkedDevicesSection
        case .trust:
            overviewStatusSection
        case .horizon:
            overviewHorizonSection
        case .sleep:
            sleepBoundarySection
            wakeAlarmSection
        case .activity:
            embeddedBridgeSection
            connectRuntimeSection
        case .recovery:
            recoverySection
        case .providers:
            integrationsProvidersSection
        case .accounts:
            integrationsAccountsSection
        case .projects:
            controlProjectsSection
        case .capabilities:
            controlCapabilitiesSection
        case .appearance:
            appearanceSection
        case .accessibility:
            accessibilitySection
        case .documentation:
            docsSection
        }
    }

    private var overviewStatusSection: some View {
        Section("Status") {
            ConnectionSummaryRow(store: store)
        }
    }

    private var overviewHorizonSection: some View {
        Section("Activity") {
            ContextValueRow(label: "Last sync", value: store.lastSyncAt.map(formatDate) ?? "No live sync yet")
            ContextValueRow(label: "Queued actions", value: "\(store.pendingActionCount)")
            ContextValueRow(label: "Signals cached", value: "\(store.signals.count)")
            ContextValueRow(label: "Linked nodes", value: "\(store.linkedNodes.count)")
            planningProfileSummary
        }
    }

    private var sleepBoundarySection: some View {
        Section("Sleep boundary") {
            if let boundary = store.now?.sleep_boundary {
                ContextValueRow(label: "Session", value: boundary.session_date.isEmpty ? "Unknown" : boundary.session_date)
                ContextValueRow(label: "Source", value: boundary.source_kind)
                ContextValueRow(label: "Confidence", value: boundary.confidence)
                if let lastKind = boundary.last_signal_kind {
                    ContextValueRow(label: "Last signal", value: lastKind)
                }
            } else {
                Text("No boundary metadata is cached yet.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }

            HStack {
                Button {
                    Task { await submitSleepBoundary(kind: "wake", sourceAPI: "ios_manual_wake") }
                } label: {
                    Label("Wake", systemImage: "sun.max")
                }
                .disabled(sleepActionBusy)

                Button {
                    Task { await submitSleepBoundary(kind: "bedtime_intent", sourceAPI: "ios_manual_bedtime") }
                } label: {
                    Label("Bed", systemImage: "moon")
                }
                .disabled(sleepActionBusy)
            }

            if let sleepActionMessage {
                Text(sleepActionMessage)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
    }

    private var wakeAlarmSection: some View {
        Section("Vel wake alarms") {
            DatePicker("Next wake", selection: $wakeAlarmDate, displayedComponents: [.date, .hourAndMinute])

            Button {
                Task { await scheduleWakeAlarm() }
            } label: {
                Label("Schedule Vel Alarm", systemImage: "alarm")
            }
            .disabled(sleepActionBusy)

            if wakeAlarmRecords.isEmpty {
                Text("No Vel-owned wake alarms are stored on this device.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            } else {
                ForEach(wakeAlarmRecords) { record in
                    HStack(alignment: .firstTextBaseline) {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(record.label)
                                .font(.subheadline.weight(.semibold))
                            Text(formatDate(record.scheduledAt))
                                .font(.caption)
                                .foregroundStyle(.secondary)
                        }
                        Spacer()
                        Button(role: .destructive) {
                            Task { await cancelWakeAlarm(record) }
                        } label: {
                            Label("Cancel", systemImage: "trash")
                        }
                        .buttonStyle(.bordered)
                        .disabled(sleepActionBusy)
                    }
                }
            }
        }
    }

    private var embeddedBridgeSection: some View {
        let configuration = appEnvironment.embeddedBridge.configuration
        let runtimeStatus = appEnvironment.embeddedBridge.runtimeStatus
        let bridgeGroups: [(title: String, flows: [(String, EmbeddedAppleFlow)])] = [
            (
                "Core packets",
                [
                    ("Cached now hydration", .cachedNowHydration),
                    ("Local quick capture", .localQuickActionPreparation),
                    ("Offline request packaging", .offlineRequestPackaging),
                    ("Domain helpers", .deterministicDomainHelpers),
                    ("Local queued action packaging", .localQueuedActionPackaging),
                ]
            ),
            (
                "Voice and thread packets",
                [
                    ("Local thread draft packaging", .localThreadDraftPackaging),
                    ("Local voice capture packaging", .localVoiceCapturePackaging),
                    ("Local voice quick action packaging", .localVoiceQuickActionPackaging),
                    ("Local voice continuity packaging", .localVoiceContinuityPackaging),
                    ("Local voice continuity summary packaging", .localVoiceContinuitySummaryPackaging),
                    ("Local voice offline response packaging", .localVoiceOfflineResponsePackaging),
                    ("Local voice cached query packaging", .localVoiceCachedQueryPackaging),
                    ("Local assistant entry fallback packaging", .localAssistantEntryFallbackPackaging),
                ]
            ),
            (
                "Linking and shell packets",
                [
                    ("Local linking settings normalization", .localLinkingSettingsNormalization),
                    ("Local linking request packaging", .localLinkingRequestPackaging),
                    ("Local linking feedback packaging", .localLinkingFeedbackPackaging),
                    ("Local app shell feedback packaging", .localAppShellFeedbackPackaging),
                    ("Local capture metadata packaging", .localCaptureMetadataPackaging),
                ]
            ),
        ]

        return Section("Runtime bridge") {
            if appEnvironment.featureCapabilities.supportsEmbeddedRustBridge {
                Text("Bridge is enabled for this surface.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            } else {
                Text("Bridge is disabled on this device surface.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }

            DisclosureGroup("Bridge diagnostics") {
                Text("Runtime mode: \(configuration.mode.rawValue)")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
                Text("Target: \(configuration.target.rawValue)")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
                Text("Runtime status: \(runtimeStatus.isOperational(for: configuration) ? "operational" : "not operational")")
                    .font(.caption2)
                    .foregroundStyle(runtimeStatus.isOperational(for: configuration) ? .green : .secondary)
                Text("Library in build: \(configuration.isBridgeAvailableInBuild ? "yes" : "no")")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
                if let source = runtimeStatus.resolvedSource {
                    Text("Runtime source: \(source)")
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                } else {
                    Text("Runtime source: unresolved")
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                }
                if !runtimeStatus.attemptedPaths.isEmpty {
                    Text("Lookup attempts: \(runtimeStatus.attemptedPaths.count)")
                        .font(.caption2)
                        .foregroundStyle(.tertiary)
                }
                if !runtimeStatus.missingApprovedFlows(for: configuration).isEmpty {
                    Text(
                        "Missing approved flows: \(runtimeStatus.missingApprovedFlows(for: configuration).map(\.rawValue).joined(separator: ", "))"
                    )
                        .font(.caption2)
                        .foregroundStyle(.yellow)
                }

                ForEach(Array(bridgeGroups.enumerated()), id: \.offset) { _, group in
                    VStack(alignment: .leading, spacing: 6) {
                        Text(group.title)
                            .font(.caption)
                            .foregroundStyle(.secondary)
                        ForEach(Array(group.flows.enumerated()), id: \.offset) { _, item in
                            BoolStatusRow(label: "\(item.0) permitted", value: configuration.permits(item.1))
                            BoolStatusRow(label: "\(item.0) symbol loaded", value: runtimeStatus.symbolAvailable(for: item.1))
                        }
                    }
                    .padding(.vertical, 2)
                }

                if configuration.approvedFlows.isEmpty {
                    Text("No embedded bridge flows are currently permitted.")
                        .font(.caption)
                        .foregroundStyle(.yellow)
                } else {
                    let approved = configuration.approvedFlows
                        .map { $0.rawValue }
                        .sorted()
                        .joined(separator: ", ")
                    Text("Approved flows: \(approved)")
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                }
            }
        }
    }

    @ViewBuilder
    private var planningProfileSummary: some View {
        if let planningProfile = store.planningProfile {
            let profile = planningProfile.profile
            let activeBlocks = profile.routine_blocks.filter { $0.active }.count
            let activeConstraints = profile.planning_constraints.filter { $0.active }.count
            VStack(alignment: .leading, spacing: 6) {
                Text("Planning profile")
                    .font(.caption)
                    .foregroundStyle(.secondary)
                Text("Routine blocks: \(activeBlocks) active of \(profile.routine_blocks.count)")
                    .font(.caption)
                Text("Constraints: \(activeConstraints) active of \(profile.planning_constraints.count)")
                    .font(.caption)
                if let firstBlock = profile.routine_blocks.first {
                    Text("Next anchor: \(firstBlock.label) \(firstBlock.start_local_time)-\(firstBlock.end_local_time)")
                        .font(.caption2)
                        .foregroundStyle(.tertiary)
                }
                if let proposalSummary = planningProfile.proposal_summary {
                    Text("Proposal continuity: \(proposalSummary.pending_count) pending")
                        .font(.caption)
                    if let latestPending = proposalSummary.latest_pending {
                        Text("Pending: \(latestPending.title)")
                            .font(.caption2)
                            .foregroundStyle(.secondary)
                    }
                    if let latestApplied = proposalSummary.latest_applied {
                        Text("Last applied: \(latestApplied.title)")
                            .font(.caption2)
                            .foregroundStyle(.tertiary)
                    } else if let latestFailed = proposalSummary.latest_failed {
                        Text("Last failed: \(latestFailed.title)")
                            .font(.caption2)
                            .foregroundStyle(.red)
                    }
                }
            }
        } else {
            Text("Routine blocks and planning constraints load from the backend-owned planning profile used by day plan and reflow.")
                .font(.caption)
                .foregroundStyle(.secondary)
        }
    }

    private var endpointOverrideSection: some View {
        Section("Core settings") {
            TextField("http://host:4130", text: $baseURLOverride)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()

            Button("Save and reconnect") {
                store.setBaseURLOverride(baseURLOverride)
                Task { await store.refresh() }
            }
            .velProminentActionButtonStyle()

            Button("Clear override") {
                baseURLOverride = ""
                store.setBaseURLOverride(nil)
                Task { await store.refresh() }
            }
            .velActionButtonStyle()

            Text("Resolution order: trusted LAN routes, configured LAN/base routes, discovered routes, Tailscale, then simulator loopback.")
                .font(.caption2)
                .foregroundStyle(.tertiary)
        }
    }

    private var connectRuntimeSection: some View {
        Section("Supervised runtime") {
            Text("Use this only for supervised runtime debugging. Daily work should stay in `Now` and `Threads`.")
                .font(.caption)
                .foregroundStyle(.secondary)

            TextField("run_...", text: $connectInstanceID)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
                .font(.system(.body, design: .monospaced))

            if !connectRecentInstances.isEmpty {
                Picker("Recent runtime", selection: Binding(
                    get: {
                        selectedConnectRecentID.isEmpty
                            ? (connectRecentInstances.first?.id ?? "")
                            : selectedConnectRecentID
                    },
                    set: { newValue in
                        selectedConnectRecentID = newValue
                        if !newValue.isEmpty {
                            connectInstanceID = newValue
                            if let instance = connectRecentInstances.first(where: { $0.id == newValue }) {
                                connectStatusMessage = "Selected \(instance.display_name) (\(instance.id))."
                            }
                        }
                    }
                )) {
                    ForEach(connectRecentInstances, id: \.id) { instance in
                        Text("\(instance.display_name) • \(instance.id)")
                            .tag(instance.id)
                    }
                }
            }

            Button(resolvingConnectInstance ? "Resolving..." : "Use latest running instance") {
                Task { await useLatestRunningConnectInstance() }
            }
            .velActionButtonStyle()
            .disabled(resolvingConnectInstance)

            HStack {
                Button(connectStreaming ? "Reattach" : "Attach + stream") {
                    Task { await attachAndStartConnectStream() }
                }
                .velProminentActionButtonStyle()
                .disabled(connectInstanceID.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)

                Button("Stop stream") {
                    stopConnectStream()
                }
                .velActionButtonStyle()
                .disabled(!connectStreaming)
            }

            HStack {
                TextField("stdin input", text: $connectInput)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                Button("Send") {
                    Task { await sendConnectInput() }
                }
                .velActionButtonStyle()
                .disabled(connectInput.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
            }

            Button("Terminate runtime") {
                Task { await terminateConnectRuntime() }
            }
            .velActionButtonStyle()
            .disabled(connectInstanceID.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)

            if let connectStatusMessage, !connectStatusMessage.isEmpty {
                Text(connectStatusMessage)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }

            if connectEvents.isEmpty {
                Text("No streamed events yet.")
                    .font(.caption2)
                    .foregroundStyle(.tertiary)
            } else {
                ForEach(Array(connectEvents.suffix(40).enumerated()), id: \.element.id) { _, event in
                    VStack(alignment: .leading, spacing: 2) {
                        Text("[\(event.id)] \(event.stream)")
                            .font(.caption2)
                            .foregroundStyle(.secondary)
                        Text(event.chunk)
                            .font(.caption2.monospaced())
                            .textSelection(.enabled)
                    }
                }
            }
        }
    }

    private var linkingSection: some View {
        Section("Node pairing") {
            scopeToggle(label: "Read context", value: $pairingReadContext)
            scopeToggle(label: "Write safe actions", value: $pairingWriteSafeActions)
            scopeToggle(label: "Execute repo tasks", value: $pairingExecuteRepoTasks)

            phoneCompanionEnrollmentSection

            discoveredNodeSection

            Button(isIssuingPairingToken ? "Pairing..." : "Pair nodes") {
                Task { await issuePairingToken() }
            }
            .velProminentActionButtonStyle()
            .disabled(isIssuingPairingToken)

            if let prompt = store.localIncomingLinkingPrompt {
                incomingPromptSection(prompt)
            } else {
                manualPhonePairingSection
            }
            if let pairingToken {
                currentTokenSection(pairingToken)
            }
            if let pairingFeedback, !pairingFeedback.isEmpty {
                Text(pairingFeedback)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
    }

    private var phoneCompanionEnrollmentSection: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text("This phone")
                .font(.subheadline.weight(.semibold))
            if let feedback = store.companionPairingFeedback, !feedback.isEmpty {
                Text(feedback)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            if let identity = store.phoneCompanionIdentity {
                Text(identity.node_display_name)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                Text(identity.node_id)
                    .font(.caption2.monospaced())
                    .foregroundStyle(.tertiary)
            }
            if let trusted = store.trustedAuthority {
                Text("Paired with \(trusted.authority_display_name)")
                    .font(.caption)
                    .foregroundStyle(.secondary)
                Text("Reachability: \(store.isReachable ? "reachable" : "unreachable")")
                    .font(.caption2)
                    .foregroundStyle(store.isReachable ? .green : .orange)
                if let lastSynced = store.lastSyncAt {
                    Text("Last synced \(lastSynced.formatted(date: .abbreviated, time: .shortened))")
                        .font(.caption2)
                        .foregroundStyle(.tertiary)
                }
            } else {
                Text("Not paired to a desktop authority yet.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
    }

    @ViewBuilder
    private var discoveredNodeSection: some View {
        if store.discoveredWorkers.isEmpty {
            VStack(alignment: .leading, spacing: 8) {
                if let statusMessage = store.clusterWorkersStatusMessage, !statusMessage.isEmpty {
                    Text(statusMessage)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                } else if store.isReachable {
                    Text("Connected to veld, but no unlinked companion nodes are active right now.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                } else {
                    Text("No unlinked discovered nodes are active right now.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }

                let discoveredRoutes = VelEndpointResolver.discoveredBaseURLs()
                if !discoveredRoutes.isEmpty {
                    Text("Discovered routes")
                        .font(.caption)
                        .foregroundStyle(.tertiary)
                    ForEach(Array(discoveredRoutes.prefix(3)), id: \.absoluteString) { route in
                        Text(route.absoluteString)
                            .font(.caption2)
                            .foregroundStyle(.tertiary)
                    }
                }
            }
        } else {
            Text("\(store.discoveredWorkers.count) companion node\(store.discoveredWorkers.count == 1 ? "" : "s") available")
                .font(.caption)
                .foregroundStyle(.secondary)

            ForEach(store.discoveredWorkers) { worker in
                VStack(alignment: .leading, spacing: 8) {
                    HStack(alignment: .center) {
                        Text(worker.node_display_name)
                            .font(.subheadline.weight(.semibold))
                        Spacer()
                        if (selectedDiscoveredNodeID ?? store.discoveredWorkers.first?.node_id) == worker.node_id {
                            Text("Selected")
                                .font(.caption2.weight(.semibold))
                                .padding(.horizontal, 8)
                                .padding(.vertical, 4)
                                .background(Color.orange.opacity(0.14), in: Capsule())
                        } else {
                            Button("Use for pairing") {
                                selectedDiscoveredNodeID = worker.node_id
                            }
                            .buttonStyle(.plain)
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(.orange)
                        }
                    }

                    RemoteNodeSummaryCard(
                        title: worker.node_display_name,
                        subtitle: worker.sync_status ?? worker.status,
                        routes: store.collectRemoteRoutes(
                            syncBaseURL: worker.sync_base_url,
                            tailscaleBaseURL: worker.tailscale_base_url,
                            lanBaseURL: worker.lan_base_url,
                            publicBaseURL: nil
                        ).map { RouteSummary(label: $0.label, baseURL: $0.baseURL) },
                        prompt: worker.incoming_linking_prompt
                    )
                }
            }
        }
    }

    private func incomingPromptSection(_ prompt: LinkingPromptData) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("Incoming prompt from \(prompt.issued_by_node_display_name ?? prompt.issued_by_node_id)")
                .font(.subheadline.weight(.semibold))
            Text(scopeSummary(prompt.scopes))
                .font(.caption)
                .foregroundStyle(.secondary)
            ForEach(routeSummaries(prompt: prompt, store: store), id: \.baseURL) { route in
                Text("\(route.label): \(route.baseURL)")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
            }
            TextField(
                "ABC-123",
                text: Binding(
                    get: { pairingCodeInput },
                    set: { pairingCodeInput = store.normalizePairingTokenInput($0) }
                )
            )
            .textInputAutocapitalization(.characters)
            .autocorrectionDisabled()
            .keyboardType(.asciiCapable)

            Button(isRedeemingPairingToken ? "Entering..." : "Enter token") {
                Task { await redeemPairingToken(using: prompt) }
            }
            .velActionButtonStyle()
            .disabled(isRedeemingPairingToken)
        }
    }

    private var manualPhonePairingSection: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("Pair this phone")
                .font(.subheadline.weight(.semibold))
            TextField(
                "Pairing key or vel://pair URL",
                text: Binding(
                    get: { pairingCodeInput },
                    set: { pairingCodeInput = store.normalizePairingTokenInput($0) }
                )
            )
            .textInputAutocapitalization(.characters)
            .autocorrectionDisabled()
            .keyboardType(.asciiCapable)

            Button(isRedeemingPairingToken ? "Pairing..." : "Pair phone") {
                Task { await redeemPairingToken(using: nil) }
            }
            .velActionButtonStyle()
            .disabled(isRedeemingPairingToken)
        }
    }

    private func currentTokenSection(_ pairingToken: PairingTokenData) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Text("Current token")
                .font(.subheadline.weight(.semibold))
            Text(pairingToken.token_code)
                .font(.system(.body, design: .monospaced))
            Text("Expires \(pairingToken.expires_at)")
                .font(.caption)
                .foregroundStyle(.secondary)
            Text(scopeSummary(pairingToken.scopes))
                .font(.caption)
                .foregroundStyle(.secondary)
            ForEach(routeSummaries(pairingToken: pairingToken), id: \.baseURL) { route in
                Text("\(route.label): \(route.baseURL)")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
            }
        }
    }

    private var linkedDevicesSection: some View {
        Section("Linked nodes") {
            if store.linkedNodes.isEmpty {
                Text("No linked devices yet.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            } else {
                ForEach(store.linkedNodes) { node in
                    linkedDeviceRow(node)
                        .padding(.vertical, 6)
                }
            }
        }
    }

    private func linkedDeviceRow(_ node: LinkedNodeData) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(node.node_display_name)
                .font(.headline)
            Text(scopeSummary(linkedPermissionDrafts[node.node_id] ?? node.scopes))
                .font(.caption)
                .foregroundStyle(.secondary)

            ForEach(store.collectRemoteRoutes(
                syncBaseURL: node.sync_base_url,
                tailscaleBaseURL: node.tailscale_base_url,
                lanBaseURL: node.lan_base_url,
                publicBaseURL: node.public_base_url
            ).map { RouteSummary(label: $0.label, baseURL: $0.baseURL) }, id: \.baseURL) { route in
                Text("\(route.label): \(route.baseURL)")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
            }

            scopeToggle(
                label: "Read context",
                value: Binding(
                    get: { (linkedPermissionDrafts[node.node_id] ?? node.scopes).read_context },
                    set: { setLinkedScope(nodeID: node.node_id, field: .readContext, value: $0, fallback: node.scopes) }
                )
            )
            scopeToggle(
                label: "Write safe actions",
                value: Binding(
                    get: { (linkedPermissionDrafts[node.node_id] ?? node.scopes).write_safe_actions },
                    set: { setLinkedScope(nodeID: node.node_id, field: .writeSafeActions, value: $0, fallback: node.scopes) }
                )
            )
            scopeToggle(
                label: "Execute repo tasks",
                value: Binding(
                    get: { (linkedPermissionDrafts[node.node_id] ?? node.scopes).execute_repo_tasks },
                    set: { setLinkedScope(nodeID: node.node_id, field: .executeRepoTasks, value: $0, fallback: node.scopes) }
                )
            )

            Button("Request updated access") {
                Task { await renegotiateLinkedNode(node) }
            }
            .velActionButtonStyle()

            Button(unpairingNodeID == node.node_id ? "Unpairing..." : "Unpair", role: .destructive) {
                confirmUnpairNodeID = node.node_id
            }
            .velActionButtonStyle()
            .disabled(unpairingNodeID == node.node_id)
        }
    }

    private var operatorAuthSection: some View {
        Section("Operator access") {
            SecureField("x-vel-operator-token", text: $operatorToken)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()

            Button("Save auth and reconnect") {
                let trimmed = operatorToken.trimmingCharacters(in: .whitespacesAndNewlines)
                if trimmed.isEmpty {
                    UserDefaults.standard.removeObject(forKey: "vel_operator_token")
                } else {
                    UserDefaults.standard.set(trimmed, forKey: "vel_operator_token")
                }
                store.client.configuration = .shared()
                Task { await store.refresh() }
            }
            .velActionButtonStyle()

            Text("Operator-authenticated /v1 routes send x-vel-operator-token when configured.")
                .font(.caption2)
                .foregroundStyle(.tertiary)
        }
    }

    @ViewBuilder
    private var recoverySection: some View {
        Section("Recovery") {
            Text("Apple now exposes the same recovery-oriented shell grouping as web, while the deepest per-provider repair controls still live in the backend-owned web surface.")
                .font(.caption)
                .foregroundStyle(.secondary)

            ContextValueRow(label: "Reachable", value: store.isReachable ? "Yes" : "No")
            ContextValueRow(label: "Configured route", value: store.configuredBaseURLHint)
            ContextValueRow(label: "Active route", value: store.activeBaseURL)
            ContextValueRow(label: "Pending queued actions", value: "\(store.pendingActionCount)")

            if let message = store.errorMessage, !message.isEmpty {
                Text(message)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }

            if let routeAttemptSummary = store.routeAttemptSummary, !routeAttemptSummary.isEmpty {
                DisclosureGroup("Route attempts") {
                    Text(routeAttemptSummary)
                        .font(.caption2.monospaced())
                        .foregroundStyle(.secondary)
                        .textSelection(.enabled)
                }
            }
        }

        docsSection
    }

    private var integrationsProvidersSection: some View {
        Section("Providers") {
            Text("Provider truth stays backend-owned. Apple now mirrors the web information architecture here with live integration state from the same authority routes.")
                .font(.caption)
                .foregroundStyle(.secondary)

            if let integrationActionMessage, !integrationActionMessage.isEmpty {
                Text(integrationActionMessage)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }

            if let settings = store.operatorSettings, let llm = settings.llm {
                VStack(alignment: .leading, spacing: 6) {
                    Text("LLM routing")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.secondary)
                    ContextValueRow(label: "Default profile", value: llm.default_chat_profile_id)
                    ContextValueRow(label: "Fallback profile", value: llm.fallback_chat_profile_id)
                    ContextValueRow(label: "Profiles", value: "\(llm.profiles.count)")
                    ForEach(llm.profiles.prefix(4)) { profile in
                        VStack(alignment: .leading, spacing: 2) {
                            HStack {
                                Text(profile.id)
                                    .font(.caption.weight(.semibold))
                                Spacer()
                                Text(profile.enabled ? "Enabled" : "Disabled")
                                    .font(.caption2)
                                    .foregroundStyle(profile.enabled ? .orange : .secondary)
                            }
                            Text("\(profile.provider) • \(profile.model)")
                                .font(.caption2)
                                .foregroundStyle(.secondary)
                            Text(profile.base_url)
                                .font(.caption2)
                                .foregroundStyle(.tertiary)
                            if let healthMessage = llmHealthMessages[profile.id] {
                                Text(healthMessage)
                                    .font(.caption2)
                                    .foregroundStyle(.secondary)
                            }
                            HStack {
                                Button(integrationActionBusyID == "health-\(profile.id)" ? "Checking health..." : "Check health") {
                                    Task { await checkLlmProfileHealth(profileID: profile.id) }
                                }
                                .velActionButtonStyle()
                                .disabled(integrationActionBusyID != nil)

                                Button(profile.id == settings.llm?.default_chat_profile_id ? "Default chat" : "Set default") {
                                    Task { await setDefaultLlmProfile(profile.id) }
                                }
                                .velActionButtonStyle()
                                .disabled(integrationActionBusyID != nil || !profile.enabled || profile.id == settings.llm?.default_chat_profile_id)

                                let fallbackID = settings.llm?.fallback_chat_profile_id
                                Button(profile.id == fallbackID ? "Fallback" : "Set fallback") {
                                    Task { await setFallbackLlmProfile(profile.id) }
                                }
                                .velActionButtonStyle()
                                .disabled(
                                    integrationActionBusyID != nil
                                        || !profile.enabled
                                        || profile.id == settings.llm?.default_chat_profile_id
                                        || profile.id == fallbackID
                                )
                            }
                        }
                        .padding(.vertical, 2)
                    }
                }
            }

            if let integrations = store.operatorIntegrations {
                VStack(alignment: .leading, spacing: 6) {
                    Text("Connected providers")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.secondary)

                    providerSummaryRow(
                        title: "Google Calendar",
                        configured: integrations.google_calendar.configured,
                        connected: integrations.google_calendar.connected,
                        detail: integrations.google_calendar.guidance?.detail
                            ?? integrations.google_calendar.last_error
                            ?? "Calendar connection healthy."
                    )
                    HStack {
                        Button(integrationActionBusyID == "google-auth" ? "Starting auth..." : "Start Google auth") {
                            Task { await startGoogleCalendarAuth() }
                        }
                        .velActionButtonStyle()
                        .disabled(integrationActionBusyID != nil)

                        if integrations.google_calendar.configured {
                            Button(integrationActionBusyID == "google-disconnect" ? "Disconnecting..." : "Disconnect Google") {
                                Task { await disconnectGoogleCalendar() }
                            }
                            .velActionButtonStyle()
                            .disabled(integrationActionBusyID != nil)
                        }
                    }
                    providerSummaryRow(
                        title: "Todoist",
                        configured: integrations.todoist.configured,
                        connected: integrations.todoist.connected,
                        detail: integrations.todoist.guidance?.detail
                            ?? integrations.todoist.last_error
                            ?? "Todoist connection healthy."
                    )
                    if integrations.todoist.configured {
                        Button(integrationActionBusyID == "todoist-disconnect" ? "Disconnecting..." : "Disconnect Todoist") {
                            Task { await disconnectTodoist() }
                        }
                        .velActionButtonStyle()
                        .disabled(integrationActionBusyID != nil)
                    }

                    localProviderSummaryRow(title: "Activity", sourceKey: "activity", provider: integrations.activity)
                    localProviderSummaryRow(title: "Health", sourceKey: "health", provider: integrations.health)
                    localProviderSummaryRow(title: "Git", sourceKey: "git", provider: integrations.git)
                    localProviderSummaryRow(title: "Messaging", sourceKey: "messaging", provider: integrations.messaging)
                    localProviderSummaryRow(title: "Reminders", sourceKey: "reminders", provider: integrations.reminders)
                    localProviderSummaryRow(title: "Notes", sourceKey: "notes", provider: integrations.notes)
                    localProviderSummaryRow(title: "Transcripts", sourceKey: "transcripts", provider: integrations.transcripts)
                }
            } else {
                Text("Integration detail is unavailable right now. Reconnect with operator access to load provider posture.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
    }

    private var integrationsAccountsSection: some View {
        Section("Accounts") {
            Text("Account and source connections now load from the backend instead of being reduced to route-discovery placeholders.")
                .font(.caption)
                .foregroundStyle(.secondary)

            ContextValueRow(label: "Connection records", value: "\(store.integrationConnections.count)")

            if store.integrationConnections.isEmpty {
                Text("No integration connections are recorded yet.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            } else {
                ForEach(store.integrationConnections.prefix(8)) { connection in
                    VStack(alignment: .leading, spacing: 4) {
                        HStack {
                            Text(connection.display_name)
                                .font(.subheadline.weight(.semibold))
                            Spacer()
                            Text(connection.status)
                                .font(.caption2)
                                .foregroundStyle(.secondary)
                        }
                        Text("\(connection.family) • \(connection.provider_key)")
                            .font(.caption)
                            .foregroundStyle(.secondary)
                        if let accountRef = connection.account_ref, !accountRef.isEmpty {
                            Text(accountRef)
                                .font(.caption2)
                                .foregroundStyle(.tertiary)
                        }
                        if let firstSetting = connection.setting_refs.first {
                            Text("\(firstSetting.setting_key): \(firstSetting.setting_value)")
                                .font(.caption2)
                                .foregroundStyle(.tertiary)
                        }
                    }
                    .padding(.vertical, 4)
                }
            }
        }
    }

    private var controlProjectsSection: some View {
        Section("Projects") {
            Text("Project truth remains authority-owned. Apple now mirrors the web `Control -> Projects` lane with a readable project registry instead of hiding it elsewhere in the shell.")
                .font(.caption)
                .foregroundStyle(.secondary)

            if systemProjects.isEmpty {
                Text("No grounded projects are available yet.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            } else {
                ForEach(projectGroups(from: systemProjects)) { group in
                    VStack(alignment: .leading, spacing: 8) {
                        Text(group.title)
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(.secondary)

                        ForEach(group.projects) { project in
                            VStack(alignment: .leading, spacing: 4) {
                                HStack {
                                    Text(project.name)
                                        .font(.subheadline.weight(.semibold))
                                    Spacer()
                                    Text(project.status.rawValue.capitalized)
                                        .font(.caption2)
                                        .foregroundStyle(project.status == .active ? .orange : .secondary)
                                }
                                Text(project.slug)
                                    .font(.caption)
                                    .foregroundStyle(.secondary)
                                Text("Repo: \(project.primary_repo.path)")
                                    .font(.caption2)
                                    .foregroundStyle(.tertiary)
                                Text("Notes: \(project.primary_notes_root.path)")
                                    .font(.caption2)
                                    .foregroundStyle(.tertiary)
                            }
                            .padding(.vertical, 4)
                        }
                    }
                    .padding(.vertical, 4)
                }
            }
        }
    }

    private var controlCapabilitiesSection: some View {
        Section("Capabilities") {
            Text("Capability scope is still backend-owned. Apple now gives the same concept a dedicated control slot, using the authority-advertised capability list rather than inventing client-only switches.")
                .font(.caption)
                .foregroundStyle(.secondary)

            BoolStatusRow(label: "Reachable authority", value: store.isReachable)
            BoolStatusRow(label: "Branch sync advertised", value: store.clusterBootstrap?.branch_sync != nil)
            BoolStatusRow(label: "Validation profiles present", value: !(store.clusterBootstrap?.validation_profiles ?? []).isEmpty)

            if advertisedCapabilities.isEmpty {
                Text("No explicit authority capability list is currently advertised.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            } else {
                ForEach(advertisedCapabilities, id: \.self) { capability in
                    HStack {
                        Text(capability)
                            .font(.caption)
                        Spacer()
                        Text("Available")
                            .font(.caption2)
                            .foregroundStyle(.orange)
                    }
                }
            }
        }
    }

    private var appearanceSection: some View {
        Section("Appearance") {
            Text("Apple uses system appearance, keeps the shared orange tint, and now also reflects the authority-owned web presentation settings when they are available.")
                .font(.caption)
                .foregroundStyle(.secondary)
            ContextValueRow(label: "Tint", value: "Orange")
            ContextValueRow(
                label: "Layout mode",
                value: horizontalSizeClass == .regular ? "Wide navigation" : "Compact navigation"
            )
            ContextValueRow(label: "Surface count", value: "Now, Threads, System")
            ContextValueRow(
                label: "Dense rows",
                value: boolLabel(store.operatorSettings?.web_settings?.dense_rows)
            )
            ContextValueRow(
                label: "Tabular numbers",
                value: boolLabel(store.operatorSettings?.web_settings?.tabular_numbers)
            )
            ContextValueRow(
                label: "Docked action bar",
                value: boolLabel(store.operatorSettings?.web_settings?.docked_action_bar)
            )
        }
    }

    private var accessibilitySection: some View {
        Section("Accessibility") {
            Text("This client leans on Apple-native typography and platform focus behavior, while also surfacing the shared accessibility posture from operator settings when available.")
                .font(.caption)
                .foregroundStyle(.secondary)
            BoolStatusRow(label: "Native grouped controls", value: true)
            BoolStatusRow(label: "System appearance respected", value: true)
            BoolStatusRow(label: "Large-screen responsive layout", value: true)
            ContextValueRow(
                label: "Reduced motion",
                value: boolLabel(store.operatorSettings?.web_settings?.reduced_motion)
            )
            ContextValueRow(
                label: "Strong focus",
                value: boolLabel(store.operatorSettings?.web_settings?.strong_focus)
            )
        }
    }

    @ViewBuilder
    private func providerSummaryRow(
        title: String,
        configured: Bool,
        connected: Bool,
        detail: String
    ) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            HStack {
                Text(title)
                    .font(.caption.weight(.semibold))
                Spacer()
                Text(connected ? "Connected" : (configured ? "Configured" : "Not configured"))
                    .font(.caption2)
                    .foregroundStyle(connected ? .orange : .secondary)
            }
            Text(detail)
                .font(.caption2)
                .foregroundStyle(.secondary)
        }
        .padding(.vertical, 2)
    }

    @ViewBuilder
    private func localProviderSummaryRow(
        title: String,
        sourceKey: String,
        provider: AppleLocalIntegrationData
    ) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            HStack {
                Text(title)
                    .font(.caption.weight(.semibold))
                Spacer()
                Text(provider.configured ? "Configured" : "Unset")
                    .font(.caption2)
                    .foregroundStyle(provider.configured ? .orange : .secondary)
            }
            Text(provider.guidance?.detail ?? provider.source_path ?? "No source path configured.")
                .font(.caption2)
                .foregroundStyle(.secondary)
            Button(integrationActionBusyID == "sync-\(sourceKey)" ? "Syncing..." : "Sync now") {
                Task { await syncIntegrationSource(sourceKey, title: title) }
            }
            .velActionButtonStyle()
            .disabled(integrationActionBusyID != nil)
            Button(integrationActionBusyID == "path-\(sourceKey)" ? "Choosing path..." : "Choose source path") {
                Task { await chooseLocalIntegrationSourcePath(sourceKey, title: title) }
            }
            .velActionButtonStyle()
            .disabled(integrationActionBusyID != nil)
        }
        .padding(.vertical, 2)
    }

    private func boolLabel(_ value: Bool?) -> String {
        guard let value else { return "Unavailable" }
        return value ? "On" : "Off"
    }

    private func startGoogleCalendarAuth() async {
        integrationActionBusyID = "google-auth"
        defer { integrationActionBusyID = nil }

        do {
            let response = try await store.startGoogleCalendarAuth()
            integrationActionMessage = "Google auth ready: \(response.auth_url)"
            if let url = URL(string: response.auth_url) {
                openURL(url)
            }
        } catch {
            integrationActionMessage = store.userFacingErrorMessage(error, context: "Could not start Google Calendar auth.")
        }
    }

    private func disconnectGoogleCalendar() async {
        integrationActionBusyID = "google-disconnect"
        defer { integrationActionBusyID = nil }

        do {
            try await store.disconnectGoogleCalendar()
            await store.refresh()
            integrationActionMessage = "Google Calendar disconnected."
        } catch {
            integrationActionMessage = store.userFacingErrorMessage(error, context: "Could not disconnect Google Calendar.")
        }
    }

    private func disconnectTodoist() async {
        integrationActionBusyID = "todoist-disconnect"
        defer { integrationActionBusyID = nil }

        do {
            try await store.disconnectTodoist()
            await store.refresh()
            integrationActionMessage = "Todoist disconnected."
        } catch {
            integrationActionMessage = store.userFacingErrorMessage(error, context: "Could not disconnect Todoist.")
        }
    }

    private func syncIntegrationSource(_ source: String, title: String) async {
        integrationActionBusyID = "sync-\(source)"
        defer { integrationActionBusyID = nil }

        do {
            let result = try await store.syncIntegrationSource(source)
            await store.refresh()
            integrationActionMessage = "\(title) sync finished with \(result.signals_ingested) signals ingested."
        } catch {
            integrationActionMessage = store.userFacingErrorMessage(error, context: "Could not sync \(title).")
        }
    }

    private func checkLlmProfileHealth(profileID: String) async {
        integrationActionBusyID = "health-\(profileID)"
        defer { integrationActionBusyID = nil }

        do {
            let health = try await store.loadLlmProfileHealth(profileID: profileID)
            llmHealthMessages[profileID] = health.message
        } catch {
            llmHealthMessages[profileID] = store.userFacingErrorMessage(error, context: "Health check failed.")
        }
    }

    private func chooseLocalIntegrationSourcePath(_ source: String, title: String) async {
        integrationActionBusyID = "path-\(source)"
        defer { integrationActionBusyID = nil }

        do {
            let selection = try await store.chooseLocalIntegrationSourcePath(integrationID: source)
            await store.refresh()
            if let path = selection.source_path, !path.isEmpty {
                integrationActionMessage = "\(title) source path set to \(path)."
            } else {
                integrationActionMessage = "\(title) source path selection updated."
            }
        } catch {
            integrationActionMessage = store.userFacingErrorMessage(error, context: "Could not choose a source path for \(title).")
        }
    }

    private func setDefaultLlmProfile(_ profileID: String) async {
        integrationActionBusyID = "default-\(profileID)"
        defer { integrationActionBusyID = nil }

        do {
            let fallbackID = store.operatorSettings?.llm?.fallback_chat_profile_id
            var patch: [String: JSONValue] = [
                "default_chat_profile_id": .string(profileID)
            ]
            if fallbackID == profileID {
                patch["fallback_chat_profile_id"] = .null
            }
            _ = try await store.updateLlmSettings(patch: patch)
            integrationActionMessage = "Default chat profile set to \(profileID)."
        } catch {
            integrationActionMessage = store.userFacingErrorMessage(error, context: "Could not update the default chat profile.")
        }
    }

    private func setFallbackLlmProfile(_ profileID: String) async {
        integrationActionBusyID = "fallback-\(profileID)"
        defer { integrationActionBusyID = nil }

        do {
            _ = try await store.updateLlmSettings(patch: [
                "fallback_chat_profile_id": .string(profileID)
            ])
            integrationActionMessage = "Fallback chat profile set to \(profileID)."
        } catch {
            integrationActionMessage = store.userFacingErrorMessage(error, context: "Could not update the fallback chat profile.")
        }
    }

    private var docsSection: some View {
        Section("Documentation") {
            ForEach(VelDocumentationCatalog.core) { doc in
                VStack(alignment: .leading, spacing: 2) {
                    Text(doc.title)
                    Text(doc.path)
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                }
            }
        }
    }

    private var pairingScopes: LinkScopeData {
        LinkScopeData(
            read_context: pairingReadContext,
            write_safe_actions: pairingWriteSafeActions,
            execute_repo_tasks: pairingExecuteRepoTasks
        )
    }

    private func issuePairingToken() async {
        isIssuingPairingToken = true
        defer { isIssuingPairingToken = false }

        do {
            let target = store.discoveredWorkers.first(where: { $0.node_id == selectedDiscoveredNodeID })
            pairingToken = try await store.issuePairingToken(scopes: pairingScopes, targetWorker: target)
            pairingFeedback = target == nil
                ? (linkingFeedback(scenario: "issue_without_target") ?? "Pair nodes code created.")
                : (linkingFeedback(scenario: "issue_with_target", nodeDisplayName: target?.node_display_name) ?? "Pair nodes code created. \(target?.node_display_name ?? "Remote client") has been prompted to enter it on that client.")
        } catch {
            pairingFeedback = store.userFacingErrorMessage(error, context: "Could not issue a pairing token.")
        }
    }

    private var defaultCompanionPairingScopes: LinkScopeData {
        LinkScopeData(
            read_context: true,
            write_safe_actions: true,
            execute_repo_tasks: false
        )
    }

    private func redeemPairingToken(using prompt: LinkingPromptData?) async {
        let normalized = store.normalizeDomainHint(store.normalizePairingTokenInput(pairingCodeInput)).uppercased()
        guard !normalized.isEmpty else {
            pairingFeedback = linkingFeedback(scenario: "redeem_empty_token") ?? "Enter the pairing token shown on the issuing node."
            return
        }

        isRedeemingPairingToken = true
        defer { isRedeemingPairingToken = false }

        do {
            let linked = try await store.redeemPairingToken(
                tokenCode: normalized,
                requestedScopes: prompt?.scopes ?? defaultCompanionPairingScopes
            )
            pairingCodeInput = ""
            pairingToken = nil
            pairingFeedback = store.companionPairingFeedback
                ?? linkingFeedback(scenario: "redeem_success", nodeDisplayName: linked.node_display_name)
                ?? "Phone paired as \(linked.node_display_name). The desktop trust artifact has been saved locally."
        } catch {
            pairingFeedback = store.userFacingErrorMessage(error, context: "Could not redeem the pairing token.")
        }
    }

    private func renegotiateLinkedNode(_ node: LinkedNodeData) async {
        isIssuingPairingToken = true
        defer { isIssuingPairingToken = false }

        do {
            let token = try await store.issuePairingToken(
                scopes: linkedPermissionDrafts[node.node_id] ?? node.scopes,
                targetWorker: store.clusterWorkers?.workers.first(where: { $0.node_id == node.node_id })
            )
            pairingToken = token
            pairingFeedback = linkingFeedback(scenario: "renegotiate_success", nodeDisplayName: node.node_display_name) ?? "Pair nodes code created for \(node.node_display_name). That client has been prompted to approve the new access."
        } catch {
            pairingFeedback = store.userFacingErrorMessage(error, context: "Could not request updated access.")
        }
    }

    private func unpair(_ node: LinkedNodeData) async {
        unpairingNodeID = node.node_id
        defer {
            unpairingNodeID = nil
            confirmUnpairNodeID = nil
        }

        do {
            try await store.revokeLinkedNode(nodeID: node.node_id)
            pairingFeedback = linkingFeedback(scenario: "unpair_success", nodeDisplayName: node.node_display_name) ?? "Unpaired \(node.node_display_name)."
        } catch {
            pairingFeedback = store.userFacingErrorMessage(error, context: "Could not unpair the linked node.")
        }
    }

    private func linkingFeedback(
        scenario: String,
        nodeDisplayName: String? = nil
    ) -> String? {
        appEnvironment.embeddedBridge.linkingFeedbackBridge.prepareLinkingFeedback(
            scenario: scenario,
            nodeDisplayName: nodeDisplayName
        )?.message
    }

    private func submitSleepBoundary(kind: String, sourceAPI: String) async {
        guard store.isReachable else {
            sleepActionMessage = "Reconnect to Vel before recording a sleep boundary."
            return
        }
        sleepActionBusy = true
        defer { sleepActionBusy = false }

        do {
            _ = try await store.client.createDayBoundarySignal(
                DayBoundarySignalCreateRequestData(
                    signal_kind: kind,
                    observed_at: Int(Date().timeIntervalSince1970),
                    source_device: "ios",
                    source_api: sourceAPI,
                    context: .object(["surface": .string("ios_system_sleep")])
                )
            )
            await store.refresh()
            sleepActionMessage = kind == "wake" ? "Wake signal recorded." : "Bedtime signal recorded."
        } catch {
            sleepActionMessage = "Could not record sleep boundary. \(error.localizedDescription)"
        }
    }

    private func scheduleWakeAlarm() async {
        sleepActionBusy = true
        defer { sleepActionBusy = false }

        do {
            let record = try await VelWakeAlarmScheduler.schedule(date: wakeAlarmDate)
            wakeAlarmRecords = VelWakeAlarmStore.upsert(record)
            await reconcileWakeAlarmRecords()
            sleepActionMessage = "Vel wake alarm scheduled."
        } catch {
            sleepActionMessage = error.localizedDescription
        }
    }

    private func cancelWakeAlarm(_ record: VelWakeAlarmRecord) async {
        sleepActionBusy = true
        defer { sleepActionBusy = false }

        let wasActive = VelWakeAlarmScheduler.isActive(id: record.id)
        if wasActive == false {
            wakeAlarmRecords = VelWakeAlarmStore.remove(id: record.id)
            sleepActionMessage = "Removed stale Vel wake alarm. AlarmKit no longer has that alarm."
            return
        }

        do {
            try await VelWakeAlarmScheduler.cancel(id: record.id)
            if VelWakeAlarmScheduler.isActive(id: record.id) == true {
                sleepActionMessage = "AlarmKit accepted cancel, but the alarm is still listed. Try cancel again."
            } else {
                wakeAlarmRecords = VelWakeAlarmStore.remove(id: record.id)
                sleepActionMessage = "Vel wake alarm canceled."
            }
        } catch {
            if VelWakeAlarmScheduler.isActive(id: record.id) == true {
                sleepActionMessage = "AlarmKit could not cancel this alarm. \(error.localizedDescription)"
            } else {
                wakeAlarmRecords = VelWakeAlarmStore.remove(id: record.id)
                sleepActionMessage = "Removed stale Vel wake alarm. AlarmKit reported: \(error.localizedDescription)"
            }
        }
    }

    private func reconcileWakeAlarmRecords() async {
        let before = wakeAlarmRecords
        let reconciled = VelWakeAlarmStore.reconcile(activeIDs: VelWakeAlarmScheduler.activeAlarmIDs())
        wakeAlarmRecords = reconciled
        if before.count > reconciled.count {
            sleepActionMessage = "Removed stale Vel wake alarm records no longer present in AlarmKit."
        }
    }

    private enum LinkedScopeField {
        case readContext
        case writeSafeActions
        case executeRepoTasks
    }

    private func setLinkedScope(
        nodeID: String,
        field: LinkedScopeField,
        value: Bool,
        fallback: LinkScopeData
    ) {
        var draft = linkedPermissionDrafts[nodeID] ?? fallback
        switch field {
        case .readContext:
            draft = LinkScopeData(
                read_context: value,
                write_safe_actions: draft.write_safe_actions,
                execute_repo_tasks: draft.execute_repo_tasks
            )
        case .writeSafeActions:
            draft = LinkScopeData(
                read_context: draft.read_context,
                write_safe_actions: value,
                execute_repo_tasks: draft.execute_repo_tasks
            )
        case .executeRepoTasks:
            draft = LinkScopeData(
                read_context: draft.read_context,
                write_safe_actions: draft.write_safe_actions,
                execute_repo_tasks: value
            )
        }
        linkedPermissionDrafts[nodeID] = draft
    }

    private func scopeToggle(label: String, value: Binding<Bool>) -> some View {
        Toggle(isOn: value) {
            Text(label)
        }
    }

    private func attachAndStartConnectStream() async {
        let runID = connectInstanceID.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !runID.isEmpty else {
            connectStatusMessage = "Enter a connect runtime id first."
            return
        }
        guard store.isReachable else {
            connectStatusMessage = "Reconnect to Vel before attaching to a runtime."
            return
        }

        do {
            let attach = try await store.client.attachConnectInstance(id: runID)
            connectStatusMessage = "Attached to \(attach.instance.display_name). Streaming from \(attach.latest_event_id.map(String.init) ?? "start")."
            startConnectStream(runID: runID, afterID: attach.latest_event_id)
        } catch {
            connectStatusMessage = "Attach failed. \(error.localizedDescription)"
        }
    }

    private func startConnectStream(runID: String, afterID: Int?) {
        connectStreamTask?.cancel()
        connectStreaming = true
        connectStreamTask = Task {
            do {
                for try await event in store.client.streamConnectInstanceEvents(
                    id: runID,
                    afterID: afterID,
                    limit: 200,
                    pollMS: 500,
                    maxEvents: nil
                ) {
                    await MainActor.run {
                        connectEvents.append(event)
                        if connectEvents.count > 500 {
                            connectEvents.removeFirst(connectEvents.count - 500)
                        }
                    }
                }
                await MainActor.run {
                    connectStreaming = false
                    connectStatusMessage = "Stream ended."
                    connectStreamTask = nil
                }
            } catch {
                if Task.isCancelled {
                    await MainActor.run {
                        connectStreaming = false
                        connectStatusMessage = "Stream stopped."
                        connectStreamTask = nil
                    }
                    return
                }
                await MainActor.run {
                    connectStreaming = false
                    connectStatusMessage = "Stream failed. \(error.localizedDescription)"
                    connectStreamTask = nil
                }
            }
        }
    }

    private func stopConnectStream() {
        connectStreamTask?.cancel()
        connectStreamTask = nil
        connectStreaming = false
        connectStatusMessage = "Stream stopped."
    }

    private func sendConnectInput() async {
        let runID = connectInstanceID.trimmingCharacters(in: .whitespacesAndNewlines)
        let input = connectInput
        guard !runID.isEmpty else {
            connectStatusMessage = "Enter a connect runtime id first."
            return
        }
        guard !input.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            connectStatusMessage = "Type input before sending."
            return
        }
        guard store.isReachable else {
            connectStatusMessage = "Reconnect to Vel before sending runtime input."
            return
        }

        do {
            let ack = try await store.client.writeConnectInstanceStdin(id: runID, input: input)
            connectInput = ""
            connectStatusMessage = "Sent \(ack.accepted_bytes) bytes."
        } catch {
            connectStatusMessage = "stdin send failed. \(error.localizedDescription)"
        }
    }

    private func terminateConnectRuntime() async {
        let runID = connectInstanceID.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !runID.isEmpty else {
            connectStatusMessage = "Enter a connect runtime id first."
            return
        }
        guard store.isReachable else {
            connectStatusMessage = "Reconnect to Vel before terminating runtime."
            return
        }

        do {
            _ = try await store.client.terminateConnectInstance(id: runID)
            stopConnectStream()
            connectStatusMessage = "Runtime terminated."
        } catch {
            connectStatusMessage = "Terminate failed. \(error.localizedDescription)"
        }
    }

    private func useLatestRunningConnectInstance() async {
        guard store.isReachable else {
            connectStatusMessage = "Reconnect to Vel before resolving runtime instances."
            return
        }

        resolvingConnectInstance = true
        defer { resolvingConnectInstance = false }

        do {
            let instances = try await store.client.listConnectInstances()
            let running = sortedRunningConnectInstances(from: instances)
            connectRecentInstances = Array(running.prefix(8))
            guard let latest = running.first else {
                connectStatusMessage = "No running connect instances found."
                return
            }
            selectedConnectRecentID = latest.id
            connectInstanceID = latest.id
            connectStatusMessage = "Selected \(latest.display_name) (\(latest.id))."
        } catch {
            connectStatusMessage = "Could not resolve connect instances. \(error.localizedDescription)"
        }
    }

    private func sortedRunningConnectInstances(from instances: [ConnectInstanceData]) -> [ConnectInstanceData] {
        instances
            .filter { $0.status == "ready" }
            .sorted { (lhs, rhs) in
                let left = lhs.last_seen_at ?? ""
                let right = rhs.last_seen_at ?? ""
                if left == right {
                    return lhs.id > rhs.id
                }
                return left > right
            }
    }
}

private struct VelWakeAlarmRecord: Codable, Identifiable, Equatable {
    let id: UUID
    let label: String
    let scheduledAt: Date
}

private enum VelWakeAlarmStore {
    private static let key = "vel_wake_alarm_records_v1"

    static func defaultWakeDate(now: Date = Date()) -> Date {
        let calendar = Calendar.current
        let tomorrow = calendar.date(byAdding: .day, value: 1, to: now) ?? now
        return calendar.date(bySettingHour: 7, minute: 30, second: 0, of: tomorrow) ?? tomorrow
    }

    static func load() -> [VelWakeAlarmRecord] {
        guard let data = UserDefaults.standard.data(forKey: key),
              let records = try? JSONDecoder().decode([VelWakeAlarmRecord].self, from: data)
        else {
            return []
        }
        return records.sorted { $0.scheduledAt < $1.scheduledAt }
    }

    static func upsert(_ record: VelWakeAlarmRecord) -> [VelWakeAlarmRecord] {
        var records = load().filter { $0.id != record.id }
        records.append(record)
        save(records)
        return load()
    }

    static func remove(id: UUID) -> [VelWakeAlarmRecord] {
        save(load().filter { $0.id != id })
        return load()
    }

    static func reconcile(activeIDs: Set<UUID>?) -> [VelWakeAlarmRecord] {
        guard let activeIDs else {
            return load()
        }
        save(load().filter { activeIDs.contains($0.id) })
        return load()
    }

    private static func save(_ records: [VelWakeAlarmRecord]) {
        if let data = try? JSONEncoder().encode(records.sorted(by: { $0.scheduledAt < $1.scheduledAt })) {
            UserDefaults.standard.set(data, forKey: key)
        }
    }
}

private enum VelWakeAlarmScheduler {
    static func schedule(date: Date) async throws -> VelWakeAlarmRecord {
        guard date > Date() else {
            throw VelWakeAlarmError.invalidDate
        }

#if canImport(AlarmKit)
        if #available(iOS 26.0, *) {
            return try await VelAlarmKitWakeScheduler.schedule(date: date)
        }
#endif
        throw VelWakeAlarmError.unavailable
    }

    static func cancel(id: UUID) async throws {
#if canImport(AlarmKit)
        if #available(iOS 26.0, *) {
            try VelAlarmKitWakeScheduler.cancel(id: id)
            return
        }
#endif
        throw VelWakeAlarmError.unavailable
    }

    static func activeAlarmIDs() -> Set<UUID>? {
#if canImport(AlarmKit)
        if #available(iOS 26.0, *) {
            return VelAlarmKitWakeScheduler.activeAlarmIDs()
        }
#endif
        return nil
    }

    static func isActive(id: UUID) -> Bool? {
        activeAlarmIDs()?.contains(id)
    }
}

private enum VelWakeAlarmError: LocalizedError {
    case invalidDate
    case unavailable

    var errorDescription: String? {
        switch self {
        case .invalidDate:
            return "Choose a future wake time."
        case .unavailable:
            return "AlarmKit is unavailable on this OS build; Vel cannot schedule prominent wake alarms here."
        }
    }
}

#if canImport(AlarmKit)
@available(iOS 26.0, *)
private struct VelAlarmMetadata: AlarmMetadata {}

#if canImport(AppIntents)
@available(iOS 26.0, *)
private struct VelWakeAlarmStopIntent: LiveActivityIntent {
    static var title: LocalizedStringResource = "Stop Vel Wake Alarm"
    static var description = IntentDescription("Record wake and prepare the Vel morning briefing.")
    static var openAppWhenRun = true

    @Parameter(title: "Alarm ID")
    var alarmID: String

    init() {
        alarmID = ""
    }

    init(alarmID: String) {
        self.alarmID = alarmID
    }

    func perform() async throws -> some IntentResult & ProvidesDialog {
        await VelWakeAlarmActionHandler.handle(
            alarmID: alarmID,
            signalKind: "wake",
            sourceAPI: "alarmkit_stop_intent",
            shouldPrepareBriefing: true
        )
        return .result(dialog: "Good morning. Opening Vel.")
    }
}

@available(iOS 26.0, *)
private struct VelWakeAlarmSnoozeIntent: LiveActivityIntent {
    static var title: LocalizedStringResource = "Snooze Vel Wake Alarm"
    static var description = IntentDescription("Record that a Vel wake alarm was snoozed.")
    static var openAppWhenRun = false

    @Parameter(title: "Alarm ID")
    var alarmID: String

    init() {
        alarmID = ""
    }

    init(alarmID: String) {
        self.alarmID = alarmID
    }

    func perform() async throws -> some IntentResult & ProvidesDialog {
        await VelWakeAlarmActionHandler.handle(
            alarmID: alarmID,
            signalKind: "alarm_snoozed",
            sourceAPI: "alarmkit_snooze_intent",
            shouldPrepareBriefing: false
        )
        return .result(dialog: "Vel wake alarm snoozed.")
    }
}

@available(iOS 26.0, *)
private enum VelWakeAlarmActionHandler {
    static func handle(
        alarmID: String,
        signalKind: String,
        sourceAPI: String,
        shouldPrepareBriefing: Bool
    ) async {
        if signalKind == "wake", let uuid = UUID(uuidString: alarmID) {
            try? AlarmManager.shared.stop(id: uuid)
        }

        for baseURL in VelEndpointResolver.candidateBaseURLs() {
            let client = VelClient(baseURL: baseURL, configuration: .shared())
            do {
                _ = try await client.createDayBoundarySignal(
                    DayBoundarySignalCreateRequestData(
                        signal_kind: signalKind,
                        observed_at: Int(Date().timeIntervalSince1970),
                        source_device: "ios",
                        source_api: sourceAPI,
                        source_ref: alarmID.isEmpty ? nil : alarmID,
                        context: .object(["surface": .string("alarmkit")])
                    )
                )
                if shouldPrepareBriefing {
                    let response = try await client.appleVoiceTurn(
                        AppleVoiceTurnRequestData(
                            transcript: "good morning",
                            surface: .iosVoice,
                            operation: .captureAndQuery,
                            intents: [.morningBriefing],
                            provenance: AppleTurnProvenanceData(
                                source_device: "ios",
                                locale: Locale.current.identifier,
                                transcript_origin: "alarmkit_intent",
                                recorded_at: nil,
                                offline_captured_at: nil,
                                queued_at: nil
                            )
                        )
                    )
                    let detail = response.evidence
                        .prefix(3)
                        .map { "\($0.label): \($0.detail)" }
                        .joined(separator: " ")
                    VelWakeBriefingHandoff.save(
                        summary: response.summary,
                        detail: detail.isEmpty ? nil : detail
                    )
                }
                return
            } catch {
                continue
            }
        }

        if shouldPrepareBriefing {
            VelWakeBriefingHandoff.save(
                summary: "Good morning. Vel could not reach the backend for the full briefing.",
                detail: "Open Vel after reconnecting to refresh Now."
            )
        }
    }
}
#endif

@available(iOS 26.0, *)
private enum VelAlarmKitWakeScheduler {
    static func schedule(date: Date) async throws -> VelWakeAlarmRecord {
        let manager = AlarmManager.shared
        let authorization = try await manager.requestAuthorization()
        guard authorization == .authorized else {
            throw VelWakeAlarmError.unavailable
        }

        let id = UUID()
        let components = Calendar.current.dateComponents([.hour, .minute], from: date)
        let hour = components.hour ?? 7
        let minute = components.minute ?? 30
        let alert = AlarmPresentation.Alert(
            title: "Wake with Vel",
            stopButton: AlarmButton(text: "Stop", textColor: .orange, systemImageName: "stop.circle"),
            secondaryButton: AlarmButton(text: "Snooze", textColor: .orange, systemImageName: "repeat"),
            secondaryButtonBehavior: .countdown
        )
        let presentation = AlarmPresentation(alert: alert)
        let attributes = AlarmAttributes(
            presentation: presentation,
            metadata: VelAlarmMetadata(),
            tintColor: Color.orange
        )
        let schedule = Alarm.Schedule.relative(.init(
            time: .init(hour: hour, minute: minute),
            repeats: .never
        ))
        let configuration = AlarmManager.AlarmConfiguration.alarm(
            schedule: schedule,
            attributes: attributes,
            stopIntent: VelWakeAlarmStopIntent(alarmID: id.uuidString),
            secondaryIntent: VelWakeAlarmSnoozeIntent(alarmID: id.uuidString)
        )
        _ = try await manager.schedule(id: id, configuration: configuration)
        return VelWakeAlarmRecord(id: id, label: "Wake with Vel", scheduledAt: date)
    }

    static func cancel(id: UUID) throws {
        try AlarmManager.shared.cancel(id: id)
    }

    static func activeAlarmIDs() -> Set<UUID>? {
        do {
            return Set(try AlarmManager.shared.alarms.map(\.id))
        } catch {
            return nil
        }
    }
}
#endif

private struct ConnectionSummaryRow: View {
    @ObservedObject var store: VelClientStore

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Label(
                store.isReachable ? "Connected to veld" : "veld unavailable, showing cache",
                systemImage: store.isReachable ? "checkmark.circle" : "wifi.exclamationmark"
            )
            .font(.subheadline)

            if let authority = store.effectiveAuthorityLabel {
                Text("Authority: \(authority)")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            if let transport = store.activeTransport {
                Text("Transport: \(transport)")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            if let baseURL = store.activeBaseURL {
                Text("Active route: \(baseURL)")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
            } else if let configuredBaseURLHint = store.configuredBaseURLHint {
                Text("Configured route: \(configuredBaseURLHint)")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
            }
            if let message = store.errorMessage, !message.isEmpty {
                Text(message)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
    }
}

private struct RouteSummary: Identifiable, Equatable {
    let label: String
    let baseURL: String

    var id: String { "\(label):\(baseURL)" }
}

private struct RemoteNodeSummaryCard: View {
    let title: String
    let subtitle: String
    let routes: [RouteSummary]
    let prompt: LinkingPromptData?

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(title)
                .font(.subheadline.weight(.semibold))
            Text(subtitle)
                .font(.caption)
                .foregroundStyle(.secondary)
            ForEach(routes) { route in
                Text("\(route.label): \(route.baseURL)")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
            }
            if let prompt {
                Text("Incoming prompt from \(prompt.issued_by_node_display_name ?? prompt.issued_by_node_id)")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
    }
}

private func scopeSummary(_ scopes: LinkScopeData) -> String {
    var labels: [String] = []
    if scopes.read_context { labels.append("read_context") }
    if scopes.write_safe_actions { labels.append("write_safe_actions") }
    if scopes.execute_repo_tasks { labels.append("execute_repo_tasks") }
    return labels.isEmpty ? "No scopes selected" : labels.joined(separator: ", ")
}

@MainActor
private func routeSummaries(prompt: LinkingPromptData, store: VelClientStore) -> [RouteSummary] {
    if let artifact = prompt.bootstrap_artifact, !artifact.endpoints.isEmpty {
        return artifact.endpoints.map { endpoint in
            RouteSummary(label: endpoint.kind, baseURL: endpoint.base_url)
        }
    }
    return store.collectRemoteRoutes(
        syncBaseURL: prompt.issuer_sync_base_url,
        tailscaleBaseURL: prompt.issuer_tailscale_base_url,
        lanBaseURL: prompt.issuer_lan_base_url,
        publicBaseURL: prompt.issuer_public_base_url
    ).map { RouteSummary(label: $0.label, baseURL: $0.baseURL) }
}

private func routeSummaries(pairingToken: PairingTokenData) -> [RouteSummary] {
    guard let artifact = pairingToken.bootstrap_artifact else {
        return []
    }
    return artifact.endpoints.map { endpoint in
        RouteSummary(label: endpoint.kind, baseURL: endpoint.base_url)
    }
}

private struct ContextValueRow: View {
    let label: String
    let value: String?

    var body: some View {
        if let value, !value.isEmpty {
            HStack {
                Text(label)
                Spacer()
                Text(value)
                    .foregroundStyle(.secondary)
            }
        }
    }
}

private struct BoolStatusRow: View {
    let label: String
    let value: Bool

    var body: some View {
        HStack {
            Text(label)
            Spacer()
            Text(value ? "Active" : "Inactive")
                .foregroundStyle(value ? .orange : .secondary)
        }
    }
}

private struct PermissionRow: View {
    let label: String
    let state: VoicePermissionState

    var body: some View {
        HStack {
            Text(label)
            Spacer()
            Label(state.displayLabel, systemImage: state.icon)
                .font(.caption)
                .foregroundStyle(state.color)
        }
    }
}

private enum VoicePermissionState: String, Codable {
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
            return "xmark.octagon"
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

private struct VoiceIntent: Codable, Equatable {
    enum Kind: String, Codable {
        case captureCreate = "capture_create"
        case commitmentCreate = "commitment_create"
        case commitmentDone = "commitment_done"
        case nudgeDone = "nudge_done"
        case nudgeSnooze = "nudge_snooze"
        case morningBriefing = "morning_briefing"
        case currentSchedule = "current_schedule"
        case queryNextCommitment = "query_next_commitment"
        case queryNudges = "query_nudges"
        case explainWhy = "explain_why"
        case behaviorSummary = "behavior_summary"
        case overdueClose = "overdue_close"
        case overdueReschedule = "overdue_reschedule"
        case overdueBackToInbox = "overdue_back_to_inbox"
        case overdueTombstone = "overdue_tombstone"
    }

    let kind: Kind
    let minutes: Int?

    init(kind: Kind, minutes: Int?) {
        self.kind = kind
        self.minutes = minutes
    }

    static let capture = VoiceIntent(kind: .captureCreate, minutes: nil)
    static let commitment = VoiceIntent(kind: .commitmentCreate, minutes: nil)
    static let commitmentDone = VoiceIntent(kind: .commitmentDone, minutes: nil)
    static let nudgeDone = VoiceIntent(kind: .nudgeDone, minutes: nil)
    static let morningBriefing = VoiceIntent(kind: .morningBriefing, minutes: nil)
    static let currentSchedule = VoiceIntent(kind: .currentSchedule, minutes: nil)
    static let queryNextCommitment = VoiceIntent(kind: .queryNextCommitment, minutes: nil)
    static let queryNudges = VoiceIntent(kind: .queryNudges, minutes: nil)
    static let explainWhy = VoiceIntent(kind: .explainWhy, minutes: nil)
    static let behaviorSummary = VoiceIntent(kind: .behaviorSummary, minutes: nil)
    static let overdueClose = VoiceIntent(kind: .overdueClose, minutes: nil)
    static let overdueReschedule = VoiceIntent(kind: .overdueReschedule, minutes: nil)
    static let overdueBackToInbox = VoiceIntent(kind: .overdueBackToInbox, minutes: nil)
    static let overdueTombstone = VoiceIntent(kind: .overdueTombstone, minutes: nil)
    static func nudgeSnooze(_ minutes: Int) -> VoiceIntent {
        VoiceIntent(kind: .nudgeSnooze, minutes: minutes)
    }

    init?(storageToken: String) {
        switch storageToken {
        case "capture_create":
            self = .capture
        case "commitment_create":
            self = .commitment
        case "commitment_done":
            self = .commitmentDone
        case "nudge_done":
            self = .nudgeDone
        case "morning_briefing":
            self = .morningBriefing
        case "current_schedule":
            self = .currentSchedule
        case "query_next_commitment":
            self = .queryNextCommitment
        case "query_nudges":
            self = .queryNudges
        case "explain_why":
            self = .explainWhy
        case "behavior_summary":
            self = .behaviorSummary
        case "overdue_close":
            self = .overdueClose
        case "overdue_reschedule":
            self = .overdueReschedule
        case "overdue_back_to_inbox":
            self = .overdueBackToInbox
        case "overdue_tombstone":
            self = .overdueTombstone
        default:
            guard storageToken.hasPrefix("nudge_snooze_"),
                  let minutesToken = storageToken
                    .replacingOccurrences(of: "nudge_snooze_", with: "")
                    .replacingOccurrences(of: "m", with: "")
                    .split(separator: "_")
                    .first,
                  let minutes = Int(minutesToken)
            else {
                return nil
            }
            self = .nudgeSnooze(minutes)
        }
    }

    var displayLabel: String {
        switch kind {
        case .captureCreate:
            return "Capture"
        case .commitmentCreate:
            return "Commitment"
        case .commitmentDone:
            return "Resolve commitment"
        case .nudgeDone:
            return "Resolve top nudge"
        case .nudgeSnooze:
            return "Snooze top nudge (\(minutes ?? 10)m)"
        case .morningBriefing:
            return "Morning briefing"
        case .currentSchedule:
            return "Current schedule"
        case .queryNextCommitment:
            return "Query next commitment"
        case .queryNudges:
            return "Active nudges"
        case .explainWhy:
            return "Explain why now"
        case .behaviorSummary:
            return "Behavior summary"
        case .overdueClose:
            return "Close overdue task"
        case .overdueReschedule:
            return "Reschedule overdue task"
        case .overdueBackToInbox:
            return "Return overdue task to inbox"
        case .overdueTombstone:
            return "Delete overdue task"
        }
    }

    var storageToken: String {
        switch kind {
        case .captureCreate:
            return "capture_create"
        case .commitmentCreate:
            return "commitment_create"
        case .commitmentDone:
            return "commitment_done"
        case .nudgeDone:
            return "nudge_done"
        case .nudgeSnooze:
            return "nudge_snooze_\(minutes ?? 10)m"
        case .morningBriefing:
            return "morning_briefing"
        case .currentSchedule:
            return "current_schedule"
        case .queryNextCommitment:
            return "query_next_commitment"
        case .queryNudges:
            return "query_nudges"
        case .explainWhy:
            return "explain_why"
        case .behaviorSummary:
            return "behavior_summary"
        case .overdueClose:
            return "overdue_close"
        case .overdueReschedule:
            return "overdue_reschedule"
        case .overdueBackToInbox:
            return "overdue_back_to_inbox"
        case .overdueTombstone:
            return "overdue_tombstone"
        }
    }

    var requiresNudgeTarget: Bool {
        kind == .nudgeDone || kind == .nudgeSnooze
    }

    var requiresCommitmentTarget: Bool {
        kind == .commitmentDone
    }

    var requiresOverdueTarget: Bool {
        overdueAction != nil
    }

    var isQuery: Bool {
        switch kind {
        case .morningBriefing, .currentSchedule, .queryNextCommitment, .queryNudges, .explainWhy, .behaviorSummary:
            return true
        case .captureCreate, .commitmentCreate, .commitmentDone, .nudgeDone, .nudgeSnooze, .overdueClose, .overdueReschedule, .overdueBackToInbox, .overdueTombstone:
            return false
        }
    }

    var appleIntent: AppleVoiceIntentData? {
        switch kind {
        case .captureCreate:
            return .capture
        case .commitmentCreate:
            return nil
        case .commitmentDone:
            return .completeCommitment
        case .nudgeDone:
            return .activeNudges
        case .nudgeSnooze:
            return .snoozeNudge
        case .morningBriefing:
            return .morningBriefing
        case .currentSchedule:
            return .currentSchedule
        case .queryNextCommitment:
            return .nextCommitment
        case .queryNudges:
            return .activeNudges
        case .explainWhy:
            return .explainWhy
        case .behaviorSummary:
            return .behaviorSummary
        case .overdueClose, .overdueReschedule, .overdueBackToInbox, .overdueTombstone:
            return nil
        }
    }

    var appleOperation: AppleRequestedOperationData? {
        switch kind {
        case .captureCreate:
            return .captureOnly
        case .commitmentCreate:
            return nil
        case .commitmentDone, .nudgeDone, .nudgeSnooze:
            return .mutation
        case .morningBriefing, .currentSchedule, .queryNextCommitment, .queryNudges, .explainWhy, .behaviorSummary:
            return .queryOnly
        case .overdueClose, .overdueReschedule, .overdueBackToInbox, .overdueTombstone:
            return nil
        }
    }

    var overdueAction: DailyLoopOverdueActionData? {
        switch kind {
        case .overdueClose:
            return .close
        case .overdueReschedule:
            return .reschedule
        case .overdueBackToInbox:
            return .backToInbox
        case .overdueTombstone:
            return .tombstone
        default:
            return nil
        }
    }

    var usesBackendVoiceTurn: Bool {
        appleIntent != nil && appleOperation != nil
    }

    var submitButtonLabel: String {
        isQuery ? "Run query" : "Submit suggested action"
    }
}

private struct VoiceIntentSuggestion {
    let intent: VoiceIntent
    let cleanedText: String
}

private enum VoiceIntentParser {
    private static let commitmentPrefixes = [
        "todo",
        "to do",
        "task",
        "remind me to",
        "remember to",
        "i need to",
        "follow up",
        "follow-up",
        "next action",
        "add commitment"
    ]

    private static let capturePrefixes = [
        "capture",
        "note",
        "idea",
        "memo",
        "log this"
    ]

    private static let minuteWords: [String: Int] = [
        "one": 1,
        "two": 2,
        "three": 3,
        "four": 4,
        "five": 5,
        "six": 6,
        "seven": 7,
        "eight": 8,
        "nine": 9,
        "ten": 10,
        "fifteen": 15,
        "twenty": 20,
        "thirty": 30,
        "forty": 40,
        "fortyfive": 45,
        "forty-five": 45,
        "fifty": 50,
        "sixty": 60
    ]

    static func suggest(for transcript: String) -> VoiceIntentSuggestion {
        let clean = cleanedTranscript(transcript)
        guard !clean.isEmpty else {
            return VoiceIntentSuggestion(intent: .capture, cleanedText: clean)
        }

        let normalized = clean.lowercased()

        if isMorningBriefingQuery(normalized) {
            return VoiceIntentSuggestion(intent: .morningBriefing, cleanedText: clean)
        }

        if isContextQuery(normalized) {
            return VoiceIntentSuggestion(intent: .currentSchedule, cleanedText: clean)
        }

        if isNextCommitmentQuery(normalized) {
            return VoiceIntentSuggestion(intent: .queryNextCommitment, cleanedText: clean)
        }

        if isNudgesQuery(normalized) {
            return VoiceIntentSuggestion(intent: .queryNudges, cleanedText: clean)
        }

        if isExplainQuery(normalized) {
            return VoiceIntentSuggestion(intent: .explainWhy, cleanedText: clean)
        }

        if isBehaviorSummaryQuery(normalized) {
            return VoiceIntentSuggestion(intent: .behaviorSummary, cleanedText: clean)
        }

        if let overdueAction = overdueActionIntent(for: normalized) {
            let stripped = stripOverduePreamble(from: clean)
            return VoiceIntentSuggestion(intent: overdueAction, cleanedText: stripped.isEmpty ? clean : stripped)
        }

        if normalized.contains("snooze") {
            return VoiceIntentSuggestion(intent: .nudgeSnooze(extractMinutes(from: normalized) ?? 10), cleanedText: clean)
        }

        if isNudgeDoneCommand(normalized) {
            return VoiceIntentSuggestion(intent: .nudgeDone, cleanedText: clean)
        }

        if isCommitmentDoneCommand(normalized) {
            let stripped = stripCommitmentDonePreamble(from: clean)
            return VoiceIntentSuggestion(intent: .commitmentDone, cleanedText: stripped.isEmpty ? clean : stripped)
        }

        if commitmentPrefixes.contains(where: { normalized.contains($0) }) {
            let stripped = stripCommitmentPreamble(from: clean)
            return VoiceIntentSuggestion(intent: .commitment, cleanedText: stripped.isEmpty ? clean : stripped)
        }

        let strippedCapture = stripCapturePreamble(from: clean)
        return VoiceIntentSuggestion(intent: .capture, cleanedText: strippedCapture.isEmpty ? clean : strippedCapture)
    }

    private static func cleanedTranscript(_ transcript: String) -> String {
        transcript.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private static func stripCommitmentPreamble(from transcript: String) -> String {
        let lowercased = transcript.lowercased()
        for prefix in commitmentPrefixes {
            if lowercased.hasPrefix(prefix) {
                let index = transcript.index(transcript.startIndex, offsetBy: prefix.count)
                return transcript[index...].trimmingCharacters(in: CharacterSet(charactersIn: ": -").union(.whitespacesAndNewlines))
            }
        }
        return transcript
    }

    private static func stripCapturePreamble(from transcript: String) -> String {
        let lowercased = transcript.lowercased()
        for prefix in capturePrefixes {
            if lowercased.hasPrefix(prefix) {
                let index = transcript.index(transcript.startIndex, offsetBy: prefix.count)
                return transcript[index...].trimmingCharacters(in: CharacterSet(charactersIn: ": -").union(.whitespacesAndNewlines))
            }
        }
        return transcript
    }

    private static func stripCommitmentDonePreamble(from transcript: String) -> String {
        let prefixes = [
            "mark ",
            "set ",
            "complete ",
            "completed ",
            "finish ",
            "finished ",
            "done ",
            "i finished ",
            "i completed "
        ]

        var value = transcript.trimmingCharacters(in: .whitespacesAndNewlines)
        let lowercased = value.lowercased()
        for prefix in prefixes {
            if lowercased.hasPrefix(prefix) {
                let index = value.index(value.startIndex, offsetBy: prefix.count)
                value = String(value[index...]).trimmingCharacters(in: .whitespacesAndNewlines)
                break
            }
        }

        let suffixes = [
            " as done",
            " done",
            " completed",
            " complete",
            " finished",
            " finish"
        ]
        for suffix in suffixes {
            if value.lowercased().hasSuffix(suffix) {
                value = String(value.dropLast(suffix.count))
                    .trimmingCharacters(in: CharacterSet(charactersIn: ": -").union(.whitespacesAndNewlines))
                break
            }
        }

        return value.trimmingCharacters(in: CharacterSet(charactersIn: ": -").union(.whitespacesAndNewlines))
    }

    private static func stripOverduePreamble(from transcript: String) -> String {
        var value = transcript.trimmingCharacters(in: .whitespacesAndNewlines)
        let prefixes = [
            "close overdue",
            "close the overdue",
            "reschedule overdue",
            "reschedule the overdue",
            "move overdue",
            "move the overdue",
            "back to inbox overdue",
            "return overdue",
            "return the overdue",
            "delete overdue",
            "delete the overdue",
            "tombstone overdue",
            "tombstone the overdue",
            "overdue"
        ]

        for prefix in prefixes {
            let lowercased = value.lowercased()
            if lowercased.hasPrefix(prefix) {
                let index = value.index(value.startIndex, offsetBy: prefix.count)
                value = String(value[index...])
                    .trimmingCharacters(in: CharacterSet(charactersIn: ": -").union(.whitespacesAndNewlines))
                break
            }
        }

        let suffixes = [
            " back to inbox",
            " to inbox",
            " done",
            " complete",
            " completed",
            " tomorrow",
            " later"
        ]
        for suffix in suffixes where value.lowercased().hasSuffix(suffix) {
            value = String(value.dropLast(suffix.count))
                .trimmingCharacters(in: CharacterSet(charactersIn: ": -").union(.whitespacesAndNewlines))
            break
        }

        return value
    }

    private static func isMorningBriefingQuery(_ text: String) -> Bool {
        [
            "good morning",
            "morning briefing",
            "start my day",
            "morning plan",
            "morning check"
        ].contains(where: { text.contains($0) })
    }

    private static func isContextQuery(_ text: String) -> Bool {
        [
            "what matters",
            "what do i need",
            "what should i do right now",
            "current context",
            "status right now"
        ].contains(where: { text.contains($0) })
    }

    private static func isNextCommitmentQuery(_ text: String) -> Bool {
        [
            "what's next",
            "what is next",
            "next commitment",
            "next task",
            "what do i have next"
        ].contains(where: { text.contains($0) })
    }

    private static func isNudgesQuery(_ text: String) -> Bool {
        [
            "active nudges",
            "active reminders",
            "my nudges",
            "my reminders",
            "what are my nudges"
        ].contains(where: { text.contains($0) })
    }

    private static func isExplainQuery(_ text: String) -> Bool {
        if text.contains("what changed") {
            return true
        }
        if text.contains("why") && (text.contains("risk") || text.contains("warning") || text.contains("nudge") || text.contains("now")) {
            return true
        }
        return false
    }

    private static func isBehaviorSummaryQuery(_ text: String) -> Bool {
        [
            "behavior summary",
            "behaviour summary",
            "activity summary",
            "health summary",
            "how am i moving"
        ].contains(where: { text.contains($0) })
    }

    private static func overdueActionIntent(for text: String) -> VoiceIntent? {
        let mentionsOverdue = text.contains("overdue") || text.contains("late task") || text.contains("late commitment")
        let backToInbox = text.contains("back to inbox") || text.contains("return to inbox") || text.contains("send to inbox")
        let reschedule = text.contains("reschedule")
            || text.contains("move overdue")
            || text.contains("move the overdue")
            || (mentionsOverdue && (text.contains("tomorrow") || text.contains("later")))
        let tombstone = text.contains("tombstone") || (mentionsOverdue && (text.contains("delete") || text.contains("remove")))
        let close = text.contains("close overdue")
            || text.contains("close the overdue")
            || (mentionsOverdue && (text.contains("done") || text.contains("complete") || text.contains("completed")))

        let candidates: [VoiceIntent] = [
            backToInbox ? .overdueBackToInbox : nil,
            reschedule ? .overdueReschedule : nil,
            tombstone ? .overdueTombstone : nil,
            close ? .overdueClose : nil,
        ].compactMap { $0 }

        return candidates.count == 1 ? candidates[0] : nil
    }

    private static func isNudgeDoneCommand(_ text: String) -> Bool {
        if text == "done" {
            return true
        }
        if text.contains("mark done") || text.contains("resolve nudge") || text.contains("done reminder") {
            return true
        }
        if text.contains("done") && (text.contains("nudge") || text.contains("reminder") || text.contains("that")) {
            return true
        }
        return false
    }

    private static func isCommitmentDoneCommand(_ text: String) -> Bool {
        let hasDoneKeyword = text.contains("done")
            || text.contains("complete")
            || text.contains("completed")
            || text.contains("finish")
            || text.contains("finished")
        guard hasDoneKeyword else { return false }

        if text.contains("nudge") || text.contains("reminder") {
            return false
        }

        if text.hasPrefix("mark ")
            || text.hasPrefix("set ")
            || text.hasPrefix("complete ")
            || text.hasPrefix("completed ")
            || text.hasPrefix("finish ")
            || text.hasPrefix("finished ")
            || text.hasPrefix("done ")
            || text.hasPrefix("i finished ")
            || text.hasPrefix("i completed ")
            || text.hasSuffix(" done")
            || text.hasSuffix(" completed")
            || text.hasSuffix(" finished")
        {
            return true
        }

        return false
    }

    private static func extractMinutes(from text: String) -> Int? {
        let parts = text.split(whereSeparator: { !$0.isNumber })
        for part in parts {
            if let value = Int(part), (1...180).contains(value) {
                return value
            }
        }

        let tokens = text
            .split(whereSeparator: { !$0.isLetter && $0 != "-" })
            .map { String($0) }
        for token in tokens {
            if let value = minuteWords[token], (1...180).contains(value) {
                return value
            }
        }

        if text.contains("half hour") || text.contains("half an hour") {
            return 30
        }
        if text.contains("quarter hour") {
            return 15
        }
        return nil
    }
}

private struct VoiceCaptureEntry: Codable, Identifiable {
    let id: UUID
    let createdAt: Date
    let transcript: String
    let suggestedIntent: VoiceIntent
    let committedIntent: VoiceIntent?
    let status: String
    let threadID: String?
    let mergedAt: Date?

    var statusLabel: String {
        if threadID != nil {
            return "Saved in Threads"
        }
        if mergedAt != nil {
            return "Merged"
        }

        switch status {
        case "pending_review":
            return "Local draft"
        case "queued":
            return "Queued locally"
        case "capture_only":
            return "Capture queued"
        case "answered_cached":
            return "Cached reply"
        case "backend_required":
            return "Backend required"
        case "needs_clarification":
            return "Needs clarification"
        case "submitted":
            return "Sent"
        case "answered":
            return "Answered"
        default:
            return status.replacingOccurrences(of: "_", with: " ").capitalized
        }
    }

    var continuityDetail: String? {
        if threadID != nil {
            return "Canonical follow-up now lives in Threads."
        }
        if let mergedAt {
            return "Recovered into canonical state at \(formatDate(mergedAt))."
        }

        switch status {
        case "queued", "capture_only":
            return "Waiting to merge once the daemon is reachable again."
        case "answered_cached":
            return "This came from cached backend state and was not re-answered locally."
        case "backend_required":
            return "Reconnect to route this through the backend-owned voice path."
        default:
            return nil
        }
    }

    var statusColor: Color {
        if threadID != nil || mergedAt != nil {
            return .green
        }

        switch status {
        case "queued", "capture_only", "pending_review":
            return .orange
        case "backend_required", "needs_clarification":
            return .yellow
        default:
            return .secondary
        }
    }
}

private struct VoiceResponse {
    let summary: String
    let detail: String?
}

private enum VelWakeBriefingHandoff {
    private static let summaryKey = "vel_pending_wake_briefing_summary"
    private static let detailKey = "vel_pending_wake_briefing_detail"
    private static let createdAtKey = "vel_pending_wake_briefing_created_at"

    static func save(summary: String, detail: String?) {
        let trimmedSummary = summary.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedSummary.isEmpty else { return }
        UserDefaults.standard.set(trimmedSummary, forKey: summaryKey)
        if let detail = detail?.trimmingCharacters(in: .whitespacesAndNewlines), !detail.isEmpty {
            UserDefaults.standard.set(detail, forKey: detailKey)
        } else {
            UserDefaults.standard.removeObject(forKey: detailKey)
        }
        UserDefaults.standard.set(Date().timeIntervalSince1970, forKey: createdAtKey)
    }

    static func consume() -> VoiceResponse? {
        guard let summary = UserDefaults.standard.string(forKey: summaryKey)?
            .trimmingCharacters(in: .whitespacesAndNewlines),
            !summary.isEmpty
        else {
            return nil
        }
        let detail = UserDefaults.standard.string(forKey: detailKey)?
            .trimmingCharacters(in: .whitespacesAndNewlines)
        UserDefaults.standard.removeObject(forKey: summaryKey)
        UserDefaults.standard.removeObject(forKey: detailKey)
        UserDefaults.standard.removeObject(forKey: createdAtKey)
        return VoiceResponse(
            summary: summary,
            detail: (detail?.isEmpty ?? true) ? nil : detail
        )
    }
}

private struct VoiceContinuitySummary {
    let headline: String
    let detail: String?
}

private struct VoiceCommandExample: Identifiable {
    let id: String
    let label: String
    let command: String

    static let defaults: [VoiceCommandExample] = [
        VoiceCommandExample(id: "morning", label: "Morning brief", command: "Good morning"),
        VoiceCommandExample(id: "context", label: "What matters", command: "What matters right now?"),
        VoiceCommandExample(id: "next", label: "What is next", command: "What's my next commitment?"),
        VoiceCommandExample(id: "nudges", label: "Active nudges", command: "What are my active nudges?"),
        VoiceCommandExample(id: "behavior", label: "Behavior summary", command: "Give me a behavior summary"),
        VoiceCommandExample(id: "done", label: "Mark meds done", command: "Mark meds done"),
        VoiceCommandExample(id: "snooze", label: "Snooze 10", command: "Snooze that 10 minutes"),
        VoiceCommandExample(id: "overdue", label: "Close overdue", command: "Close overdue task")
    ]
}

@MainActor
private final class VoiceCaptureModel: NSObject, ObservableObject {
    @Published var speechPermission: VoicePermissionState = .unknown
    @Published var microphonePermission: VoicePermissionState = .unknown
    @Published var isRecording = false
    @Published var transcript = ""
    @Published var errorMessage: String?
    @Published var suggestedIntent: VoiceIntent = .capture
    @Published var suggestedText = ""
    @Published var history: [VoiceCaptureEntry] = []
    @Published var latestResponse: VoiceResponse?
    @Published private(set) var isAssistantPlaybackActive = false
    @Published private(set) var latestDuplexState: SpeechTurnStateData = .idle

    private let speechRecognizer = SFSpeechRecognizer(locale: Locale(identifier: "en_US"))
    private let speechSynthesizer = AVSpeechSynthesizer()
    private let audioEngine = AVAudioEngine()
    private let appEnvironment: VelAppEnvironment
    private let offlineStore: VelOfflineStore
    private var recognitionRequest: SFSpeechAudioBufferRecognitionRequest?
    private var recognitionTask: SFSpeechRecognitionTask?
    private var didSaveCurrentSession = false
    private var duplexEvents: [SpeechClientEventData] = []
    private var duplexConversationID: String?
    private var duplexAudioSequenceID = 0
    private var lastDuplexPartialTranscript = ""
    private var lastDuplexFinalTranscript = ""

    var hasTranscript: Bool {
        !transcript.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    init(appEnvironment: VelAppEnvironment, offlineStore: VelOfflineStore = VelOfflineStore()) {
        self.appEnvironment = appEnvironment
        self.offlineStore = offlineStore
        super.init()
        speechSynthesizer.delegate = self
        loadHistory()
        restoreDraft()
    }

    func ensurePermissionsKnown() async {
        speechPermission = Self.mapSpeechPermission(SFSpeechRecognizer.authorizationStatus())
        microphonePermission = Self.mapMicrophonePermission(AVAudioSession.sharedInstance().recordPermission)
    }

    func requestPermissions() async {
        let speechStatus = await withCheckedContinuation { continuation in
            SFSpeechRecognizer.requestAuthorization { status in
                continuation.resume(returning: status)
            }
        }

        let micGranted = await withCheckedContinuation { continuation in
            AVAudioSession.sharedInstance().requestRecordPermission { granted in
                continuation.resume(returning: granted)
            }
        }

        speechPermission = Self.mapSpeechPermission(speechStatus)
        microphonePermission = micGranted ? .granted : .denied
    }

    func updateTranscript(_ value: String) {
        transcript = value
        let suggestion = VoiceIntentParser.suggest(for: value)
        suggestedIntent = suggestion.intent
        suggestedText = suggestion.cleanedText
        persistDraft()
    }

    func clearTranscript() {
        transcript = ""
        suggestedText = ""
        suggestedIntent = .capture
        errorMessage = nil
        offlineStore.clearVoiceDraft()
    }

    func applyCommandExample(_ value: String) {
        updateTranscript(value)
        latestResponse = nil
        errorMessage = nil
    }

    func speakLatestResponse(using store: VelClientStore) async {
        guard let latestResponse else { return }
        let parts = [latestResponse.summary, latestResponse.detail].compactMap { $0?.trimmingCharacters(in: .whitespacesAndNewlines) }
        let text = parts.joined(separator: " ")
        guard !text.isEmpty else { return }
        speechSynthesizer.stopSpeaking(at: .immediate)
        let utterance = AVSpeechUtterance(string: text)
        utterance.voice = AVSpeechSynthesisVoice(language: "en-US")
        utterance.rate = AVSpeechUtteranceDefaultSpeechRate * 0.95
        speechSynthesizer.speak(utterance)
        isAssistantPlaybackActive = true
        appendDuplexEvent(.assistantPlaybackStarted)
        await submitDuplexEventsIfReachable(using: store)
    }

    func cancelAssistantPlayback(using store: VelClientStore) async {
        guard speechSynthesizer.isSpeaking || isAssistantPlaybackActive else { return }
        speechSynthesizer.stopSpeaking(at: .immediate)
        isAssistantPlaybackActive = false
        appendDuplexEvent(.cancel)
        await submitDuplexEventsIfReachable(using: store)
    }

    func toggleRecording(using store: VelClientStore) async {
        if isRecording {
            stopRecording(saveEntry: true)
            await submitDuplexEventsIfReachable(using: store)
        } else {
            await startRecording(using: store)
        }
    }

    func submitSuggested(using store: VelClientStore) async {
        let intent = suggestedIntent
        await submit(using: store, intent: intent)
    }

    func submitAsCapture(using store: VelClientStore) async {
        await submit(using: store, intent: .capture)
    }

    func submitAsCommitment(using store: VelClientStore) async {
        await submit(using: store, intent: .commitment)
    }

    func targetHint(from nudges: [NudgeData], commitments: [CommitmentData]) -> String {
        if suggestedIntent.requiresNudgeTarget {
            guard let topNudge = nudges.first(where: { $0.state == "active" || $0.state == "snoozed" }) else {
                return "No active nudge available. Submission falls back to capture-only provenance."
            }
            return "Target nudge: \(topNudge.message)"
        }

        if suggestedIntent.requiresOverdueTarget {
            let target = suggestedText.trimmingCharacters(in: .whitespacesAndNewlines)
            if target.isEmpty {
                return "Uses the backend overdue menu. If more than one overdue item exists, type the task text first."
            }
            return "Overdue target phrase: \(target)"
        }

        if suggestedIntent.requiresCommitmentTarget {
            let target = suggestedText.trimmingCharacters(in: .whitespacesAndNewlines)
            let openCommitments = commitments.filter { $0.status == "open" }
            guard !openCommitments.isEmpty else {
                return "No open commitments available. Submission falls back to capture-only provenance."
            }
            guard !target.isEmpty else {
                return "Include commitment text, for example: “mark meds done.”"
            }

            let matches = rankedCommitmentMatches(for: target, in: openCommitments)
            if matches.isEmpty {
                return "No open commitment match for: \(target)"
            }
            if matches.count == 1 || !isAmbiguousTopMatch(matches) {
                return "Target commitment: \(matches[0].commitment.text)"
            }

            let options = matches.prefix(3).map { $0.commitment.text }.joined(separator: " | ")
            return "Ambiguous target. Could match: \(options)"
        }

        return ""
    }

    private func startRecording(using store: VelClientStore) async {
        errorMessage = nil
        transcript = ""
        suggestedIntent = .capture
        suggestedText = ""
        latestResponse = nil
        didSaveCurrentSession = false
        offlineStore.clearVoiceDraft()
        if speechSynthesizer.isSpeaking {
            appendDuplexEvent(.bargeIn)
        } else if latestDuplexState == .cancelled || latestDuplexState == .interrupted {
            appendDuplexEvent(.recover)
        } else {
            resetDuplexEvents()
        }
        speechSynthesizer.stopSpeaking(at: .immediate)
        isAssistantPlaybackActive = false

        if speechPermission == .unknown || microphonePermission == .unknown {
            await requestPermissions()
        }

        guard speechPermission == .granted else {
            errorMessage = "Speech recognition permission is required for voice capture."
            return
        }
        guard microphonePermission == .granted else {
            errorMessage = "Microphone permission is required for voice capture."
            return
        }
#if targetEnvironment(simulator)
        if ProcessInfo.processInfo.environment["SIMULATOR_DEVICE_NAME"] != nil {
            errorMessage = "Voice capture is unavailable in this simulator. Try a physical iPhone for microphone transcription."
            return
        }
#endif
        guard let speechRecognizer, speechRecognizer.isAvailable else {
            errorMessage = "Speech recognizer is currently unavailable."
            return
        }

        stopRecording(saveEntry: false)

        do {
            let audioSession = AVAudioSession.sharedInstance()
            try audioSession.setCategory(.record, mode: .measurement, options: [.duckOthers])
            try audioSession.setActive(true, options: .notifyOthersOnDeactivation)

            let request = SFSpeechAudioBufferRecognitionRequest()
            request.shouldReportPartialResults = true
            recognitionRequest = request

            let inputNode = audioEngine.inputNode
            inputNode.removeTap(onBus: 0)
            let recordingFormat = inputNode.outputFormat(forBus: 0)
            inputNode.installTap(onBus: 0, bufferSize: 1024, format: recordingFormat) { [weak self] buffer, _ in
                self?.recognitionRequest?.append(buffer)
            }

            audioEngine.prepare()
            try audioEngine.start()
            isRecording = true
            appendDuplexEvent(.startListening(surface: .ios, conversationID: currentDuplexConversationID()))
            appendDuplexAudioInput(format: recordingFormat)
            await submitDuplexEventsIfReachable(using: store)

            recognitionTask = speechRecognizer.recognitionTask(with: request) { [weak self] result, error in
                guard let self else { return }
                Task { @MainActor in
                    if let result {
                        let text = result.bestTranscription.formattedString
                        self.updateTranscript(text)
                        if result.isFinal {
                            self.appendDuplexFinalTranscript(text)
                            self.stopRecording(saveEntry: true)
                            await self.submitDuplexEventsIfReachable(using: store)
                        } else {
                            self.appendDuplexPartialTranscript(text)
                            await self.submitDuplexEventsIfReachable(using: store)
                        }
                    }

                    if let error {
                        self.errorMessage = error.localizedDescription
                        self.stopRecording(saveEntry: !self.transcript.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                    }
                }
            }
        } catch {
            errorMessage = "Could not start recording. \(error.localizedDescription)"
            stopRecording(saveEntry: false)
        }
    }

    private func stopRecording(saveEntry: Bool) {
        if audioEngine.isRunning {
            audioEngine.stop()
            audioEngine.inputNode.removeTap(onBus: 0)
        }

        recognitionRequest?.endAudio()
        recognitionRequest = nil
        recognitionTask?.cancel()
        recognitionTask = nil
        isRecording = false

        try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)

        if saveEntry {
            persistCurrentTranscriptIfNeeded()
        }
    }

    private func submit(using store: VelClientStore, intent: VoiceIntent) async {
        let text = transcript.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty else {
            errorMessage = "No transcript available. Record first or retry recognition."
            return
        }

        let primaryText = suggestedText.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
            ? text
            : suggestedText.trimmingCharacters(in: .whitespacesAndNewlines)

        if intent.overdueAction != nil {
            let result = await submitOverdueVoiceAction(
                using: store,
                transcript: text,
                primaryText: primaryText,
                intent: intent
            )
            appendHistoryEntry(
                transcript: text,
                suggestedIntent: suggestedIntent,
                committedIntent: result.committedIntent,
                status: result.historyStatus,
                threadID: result.threadID
            )
            errorMessage = result.errorMessage
            offlineStore.clearVoiceDraft()
            return
        }

        if intent.usesBackendVoiceTurn {
            let result = await submitBackendVoiceTurn(
                using: store,
                transcript: text,
                primaryText: primaryText,
                intent: intent
            )
            appendHistoryEntry(
                transcript: text,
                suggestedIntent: suggestedIntent,
                committedIntent: result.committedIntent,
                status: result.historyStatus,
                threadID: result.threadID
            )
            errorMessage = result.errorMessage
            offlineStore.clearVoiceDraft()
            return
        }

        let result = await submitViaQueuedShell(
            using: store,
            transcript: text,
            primaryText: primaryText,
            intent: intent
        )
        appendHistoryEntry(
            transcript: text,
            suggestedIntent: suggestedIntent,
            committedIntent: result.committedIntent,
            status: result.historyStatus,
            threadID: result.threadID
        )
        errorMessage = result.errorMessage
        offlineStore.clearVoiceDraft()
    }

    private func historyStatus(for intent: VoiceIntent, isReachable: Bool) -> String {
        if intent.isQuery {
            return isReachable ? "answered" : "answered_cached"
        }
        return isReachable ? "submitted" : "queued"
    }

    func setResponse(_ response: VoiceResponse) {
        setResponse(summary: response.summary, detail: response.detail)
    }

    func setResponse(summary: String, detail: String?) {
        let cleanSummary = summary.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !cleanSummary.isEmpty else {
            latestResponse = nil
            return
        }
        let cleanDetail = detail?.trimmingCharacters(in: .whitespacesAndNewlines)
        latestResponse = VoiceResponse(
            summary: cleanSummary,
            detail: (cleanDetail?.isEmpty ?? true) ? nil : cleanDetail
        )
    }

    private struct CommitmentMatch {
        let commitment: CommitmentData
        let score: Int
    }

    private func rankedCommitmentMatches(for query: String, in commitments: [CommitmentData]) -> [CommitmentMatch] {
        let normalizedQuery = normalizeForMatching(query)
        guard !normalizedQuery.isEmpty else { return [] }
        let queryTokens = Set(normalizedQuery.split(separator: " ").map(String.init))

        let matches = commitments.compactMap { commitment -> CommitmentMatch? in
            let normalizedText = normalizeForMatching(commitment.text)
            if normalizedText.isEmpty {
                return nil
            }

            var score = 0
            if !normalizedQuery.isEmpty {
                if normalizedText == normalizedQuery {
                    score += 120
                }
                if normalizedText.hasPrefix(normalizedQuery) {
                    score += 30
                }
                if normalizedText.contains(normalizedQuery) {
                    score += 80
                }
                if normalizedQuery.contains(normalizedText) {
                    score += 30
                }
            }

            let textTokens = Set(normalizedText.split(separator: " ").map(String.init))
            let overlap = queryTokens.intersection(textTokens).count
            score += overlap * 15

            guard score > 0 else { return nil }
            return CommitmentMatch(commitment: commitment, score: score)
        }

        return matches.sorted { lhs, rhs in
            if lhs.score != rhs.score {
                return lhs.score > rhs.score
            }
            switch (lhs.commitment.due_at, rhs.commitment.due_at) {
            case let (l?, r?):
                return l < r
            case (.some, .none):
                return true
            case (.none, .some):
                return false
            case (.none, .none):
                return lhs.commitment.text < rhs.commitment.text
            }
        }
    }

    private func isAmbiguousTopMatch(_ matches: [CommitmentMatch]) -> Bool {
        guard matches.count > 1 else { return false }
        let first = matches[0]
        let second = matches[1]
        return second.score >= max(first.score - 8, 35)
    }

    private struct OverdueMatch {
        let item: DailyLoopOverdueMenuItemData
        let score: Int
    }

    private func rankedOverdueMatches(
        for query: String,
        in items: [DailyLoopOverdueMenuItemData]
    ) -> [OverdueMatch] {
        let normalizedQuery = normalizeForMatching(query)
        if normalizedQuery.isEmpty, items.count == 1, let item = items.first {
            return [OverdueMatch(item: item, score: 100)]
        }
        guard !normalizedQuery.isEmpty else { return [] }
        let queryTokens = Set(normalizedQuery.split(separator: " ").map(String.init))

        let matches = items.compactMap { item -> OverdueMatch? in
            let normalizedTitle = normalizeForMatching(item.title)
            guard !normalizedTitle.isEmpty else { return nil }

            var score = 0
            if normalizedTitle == normalizedQuery {
                score += 120
            }
            if normalizedTitle.hasPrefix(normalizedQuery) {
                score += 30
            }
            if normalizedTitle.contains(normalizedQuery) {
                score += 80
            }
            if normalizedQuery.contains(normalizedTitle) {
                score += 30
            }

            let titleTokens = Set(normalizedTitle.split(separator: " ").map(String.init))
            score += queryTokens.intersection(titleTokens).count * 15
            guard score > 0 else { return nil }
            return OverdueMatch(item: item, score: score)
        }

        return matches.sorted { lhs, rhs in
            if lhs.score != rhs.score {
                return lhs.score > rhs.score
            }
            switch (lhs.item.due_at, rhs.item.due_at) {
            case let (l?, r?):
                return l < r
            case (.some, .none):
                return true
            case (.none, .some):
                return false
            case (.none, .none):
                return lhs.item.title < rhs.item.title
            }
        }
    }

    private func isAmbiguousTopOverdueMatch(_ matches: [OverdueMatch]) -> Bool {
        guard matches.count > 1 else { return false }
        let first = matches[0]
        let second = matches[1]
        return second.score >= max(first.score - 8, 35)
    }

    private func normalizeForMatching(_ text: String) -> String {
        text
            .lowercased()
            .components(separatedBy: CharacterSet.alphanumerics.inverted)
            .filter { !$0.isEmpty }
            .joined(separator: " ")
    }

    private struct VoiceSubmitResult {
        let committedIntent: VoiceIntent?
        let historyStatus: String
        let threadID: String?
        let errorMessage: String?
    }

    private func submitBackendVoiceTurn(
        using store: VelClientStore,
        transcript: String,
        primaryText: String,
        intent: VoiceIntent
    ) async -> VoiceSubmitResult {
        guard let appleIntent = intent.appleIntent, let operation = intent.appleOperation else {
            return VoiceSubmitResult(committedIntent: nil, historyStatus: "unsupported", threadID: nil, errorMessage: "This voice action is not supported by the Apple backend route.")
        }

        if store.isReachable {
            do {
                appendDuplexFinalTranscript(transcript)
                appendDuplexEvent(.assistantStarted)
                let response = try await store.client.appleVoiceTurn(
                    AppleVoiceTurnRequestData(
                        transcript: transcript,
                        surface: .iosVoice,
                        operation: operation,
                        intents: [appleIntent],
                        provenance: appleProvenance(isOfflineFallback: false)
                    )
                )
                await refreshBackendCaches(using: store)
                await store.refresh()
                setResponse(from: response, offlineStore: store.offlineStore)
                await submitDuplexEventsIfReachable(using: store)
                return VoiceSubmitResult(
                    committedIntent: intent,
                    historyStatus: response.queued_mutation?.queued == true ? "queued" : historyStatus(for: intent, isReachable: true),
                    threadID: response.thread_id,
                    errorMessage: nil
                )
            } catch {
                let fallback = await submitOfflineVoiceFallback(
                    using: store,
                    transcript: transcript,
                    primaryText: primaryText,
                    intent: intent,
                    underlyingError: error
                )
                return fallback
            }
        }

        return await submitOfflineVoiceFallback(
            using: store,
            transcript: transcript,
            primaryText: primaryText,
            intent: intent,
            underlyingError: nil
        )
    }

    private func resetDuplexEvents() {
        latestDuplexState = .idle
        duplexEvents = []
        duplexConversationID = "conv_ios_voice_\(UUID().uuidString.replacingOccurrences(of: "-", with: "").lowercased())"
        duplexAudioSequenceID = 0
        lastDuplexPartialTranscript = ""
        lastDuplexFinalTranscript = ""
    }

    private func currentDuplexConversationID() -> String {
        if let duplexConversationID {
            return duplexConversationID
        }
        let id = "conv_ios_voice_\(UUID().uuidString.replacingOccurrences(of: "-", with: "").lowercased())"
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

    private func submitDuplexEventsIfReachable(using store: VelClientStore) async {
        guard store.isReachable, !duplexEvents.isEmpty else { return }
        do {
            let response = try await store.client.appleDuplexVoiceEvents(
                AppleDuplexVoiceEventsRequestData(events: duplexEvents)
            )
            latestDuplexState = response.state.turn_state
        } catch {
            // The transcript-first Apple voice turn remains authoritative while the bridge is proved.
        }
    }

    private func submitOverdueVoiceAction(
        using store: VelClientStore,
        transcript: String,
        primaryText: String,
        intent: VoiceIntent
    ) async -> VoiceSubmitResult {
        guard store.isReachable else {
            let capturePayload = voiceCapturePayload(transcript: transcript, intent: intent)
            await store.createCapture(
                text: capturePayload,
                type: "voice_note",
                source: "apple_ios_voice"
            )
            let packet = voiceOfflineResponsePacket(scenario: "backend_required_offline")
            setResponse(
                summary: packet?.summary ?? "Reconnect to resolve overdue work.",
                detail: packet?.detail ?? "Overdue mutations require the backend confirmation contract."
            )
            return VoiceSubmitResult(
                committedIntent: nil,
                historyStatus: packet?.historyStatus ?? "backend_required",
                threadID: nil,
                errorMessage: packet?.errorPrefix ?? "Transcript preserved, but overdue actions require the backend route."
            )
        }

        guard let action = intent.overdueAction else {
            return VoiceSubmitResult(
                committedIntent: nil,
                historyStatus: "unsupported",
                threadID: nil,
                errorMessage: "This overdue voice action is not supported."
            )
        }

        do {
            let session = try await activeStandupSession(using: store)
            let menu = try await store.client.dailyLoopOverdueMenu(
                sessionID: session.id,
                request: DailyLoopOverdueMenuRequestData(today: session.session_date, include_vel_guess: true, limit: 10)
            )
            guard !menu.items.isEmpty else {
                setResponse(summary: "No overdue standup tasks.", detail: "The backend overdue menu is empty for this standup session.")
                return VoiceSubmitResult(
                    committedIntent: nil,
                    historyStatus: "needs_clarification",
                    threadID: nil,
                    errorMessage: "No overdue item is available to mutate."
                )
            }

            let matches = rankedOverdueMatches(for: primaryText, in: menu.items)
            guard let item = matches.first?.item, !isAmbiguousTopOverdueMatch(matches) else {
                let options = menu.items.prefix(3).map(\.title).joined(separator: " | ")
                setResponse(summary: "Choose the overdue task first.", detail: options.isEmpty ? nil : "Could match: \(options)")
                return VoiceSubmitResult(
                    committedIntent: nil,
                    historyStatus: "needs_clarification",
                    threadID: nil,
                    errorMessage: "Overdue voice target is ambiguous; use typed confirmation."
                )
            }
            guard item.actions.contains(action) else {
                setResponse(summary: "Action unavailable for this task.", detail: item.title)
                return VoiceSubmitResult(
                    committedIntent: nil,
                    historyStatus: "needs_clarification",
                    threadID: nil,
                    errorMessage: "The backend did not offer that overdue action for the matched task."
                )
            }

            let payload: DailyLoopOverdueReschedulePayloadData?
            if action == .reschedule {
                guard let guess = item.vel_due_guess else {
                    setResponse(summary: "Reschedule needs typed confirmation.", detail: "No Vel due-date guess was returned for \(item.title).")
                    return VoiceSubmitResult(
                        committedIntent: nil,
                        historyStatus: "needs_clarification",
                        threadID: nil,
                        errorMessage: "Reschedule requires a backend due-date guess or typed override."
                    )
                }
                payload = DailyLoopOverdueReschedulePayloadData(
                    due_at: guess.suggested_due_at,
                    source: "vel_guess"
                )
            } else {
                payload = nil
            }

            let confirm = try await store.client.dailyLoopOverdueConfirm(
                sessionID: session.id,
                request: DailyLoopOverdueConfirmRequestData(
                    commitment_id: item.commitment_id,
                    action: action,
                    payload: payload,
                    operator_reason: "apple_ios_voice_quick_reaction"
                )
            )
            let applied = try await store.client.dailyLoopOverdueApply(
                sessionID: session.id,
                request: DailyLoopOverdueApplyRequestData(
                    proposal_id: confirm.proposal_id,
                    idempotency_key: confirm.idempotency_hint,
                    confirmation_token: confirm.confirmation_token
                )
            )

            await refreshBackendCaches(using: store)
            await store.refresh()
            setResponse(
                summary: "\(overdueActionDisplayName(action)) applied.",
                detail: "\(item.title). Run \(applied.run_id)."
            )
            return VoiceSubmitResult(
                committedIntent: intent,
                historyStatus: "submitted",
                threadID: nil,
                errorMessage: nil
            )
        } catch {
            let capturePayload = voiceCapturePayload(transcript: transcript, intent: intent)
            await store.createCapture(
                text: capturePayload,
                type: "voice_note",
                source: "apple_ios_voice"
            )
            setResponse(summary: "Use typed confirmation for this overdue action.", detail: error.localizedDescription)
            return VoiceSubmitResult(
                committedIntent: nil,
                historyStatus: "needs_clarification",
                threadID: nil,
                errorMessage: "Overdue voice action did not apply. \(error.localizedDescription)"
            )
        }
    }

    private func activeStandupSession(using store: VelClientStore) async throws -> DailyLoopSessionData {
        if let session = store.standupDailyLoop {
            return session
        }
        if let session = try await store.client.activeDailyLoopSession(
            sessionDate: sessionDateForApple(),
            phase: .standup
        ) {
            return session
        }
        throw VoiceShortcutError.missingStandupSession
    }

    private func submitViaQueuedShell(
        using store: VelClientStore,
        transcript: String,
        primaryText: String,
        intent: VoiceIntent
    ) async -> VoiceSubmitResult {
        let capturePayload = voiceCapturePayload(transcript: transcript, intent: intent)
        await store.createCapture(
            text: capturePayload,
            type: "voice_note",
            source: "apple_ios_voice"
        )

        switch intent.kind {
        case .captureCreate:
            let packet = voiceOfflineResponsePacket(
                scenario: "capture_shell",
                primaryText: primaryText,
                isReachable: store.isReachable
            )
            setResponse(summary: packet?.summary ?? (store.isReachable ? "Saved voice capture." : "Voice capture queued for sync."), detail: packet?.detail ?? primaryText)
            return VoiceSubmitResult(
                committedIntent: .capture,
                historyStatus: packet?.historyStatus ?? historyStatus(for: intent, isReachable: store.isReachable),
                threadID: nil,
                errorMessage: store.isReachable ? nil : (packet?.errorPrefix ?? "Voice transcript queued for sync.")
            )
        case .commitmentCreate:
            let packet = voiceQuickActionPacket(
                intent: intent,
                primaryText: primaryText,
                targetID: nil
            )
            await store.createCommitment(text: packet?.text ?? primaryText)
            let responsePacket = voiceOfflineResponsePacket(
                scenario: "commitment_create_shell",
                primaryText: primaryText,
                isReachable: store.isReachable
            )
            setResponse(summary: responsePacket?.summary ?? (store.isReachable ? "Created commitment." : "Commitment queued for sync."), detail: responsePacket?.detail ?? primaryText)
            return VoiceSubmitResult(
                committedIntent: .commitment,
                historyStatus: responsePacket?.historyStatus ?? historyStatus(for: intent, isReachable: store.isReachable),
                threadID: nil,
                errorMessage: store.isReachable ? nil : (responsePacket?.errorPrefix ?? "Commitment request queued for sync.")
            )
        case .commitmentDone, .nudgeDone, .nudgeSnooze, .morningBriefing, .currentSchedule, .queryNextCommitment, .queryNudges, .explainWhy, .behaviorSummary, .overdueClose, .overdueReschedule, .overdueBackToInbox, .overdueTombstone:
            let packet = voiceOfflineResponsePacket(scenario: "backend_required_shell")
            setResponse(summary: packet?.summary ?? "This voice action now requires the backend Apple route.", detail: packet?.detail ?? "Reconnect to Vel so the server can interpret and answer it.")
            return VoiceSubmitResult(
                committedIntent: nil,
                historyStatus: packet?.historyStatus ?? "backend_required",
                threadID: nil,
                errorMessage: packet?.errorPrefix ?? "Transcript capture was preserved, but the action needs the backend-owned Apple route."
            )
        }
    }

    private func submitOfflineVoiceFallback(
        using store: VelClientStore,
        transcript: String,
        primaryText: String,
        intent: VoiceIntent,
        underlyingError: Error?
    ) async -> VoiceSubmitResult {
        let capturePayload = voiceCapturePayload(transcript: transcript, intent: intent)
        await store.createCapture(
            text: capturePayload,
            type: "voice_note",
            source: "apple_ios_voice"
        )

        switch intent.kind {
        case .captureCreate:
            let packet = voiceOfflineResponsePacket(scenario: "capture_offline", primaryText: primaryText)
            setResponse(summary: packet?.summary ?? "Voice capture queued for sync.", detail: packet?.detail ?? primaryText)
            return VoiceSubmitResult(
                committedIntent: .capture,
                historyStatus: packet?.historyStatus ?? "queued",
                threadID: nil,
                errorMessage: fallbackErrorMessage(prefix: packet?.errorPrefix ?? "Transcript capture queued for sync.", underlyingError: underlyingError)
            )
        case .commitmentDone:
            let target = primaryText.trimmingCharacters(in: .whitespacesAndNewlines)
            guard !target.isEmpty else {
                let packet = voiceOfflineResponsePacket(scenario: "commitment_target_missing")
                setResponse(summary: packet?.summary ?? "Commitment target is missing.", detail: packet?.detail ?? "Try phrasing like \"mark meds done.\"")
                return VoiceSubmitResult(
                    committedIntent: nil,
                    historyStatus: packet?.historyStatus ?? "needs_clarification",
                    threadID: nil,
                    errorMessage: fallbackErrorMessage(prefix: packet?.errorPrefix ?? "Commitment target missing.", underlyingError: underlyingError)
                )
            }
            let matches = rankedCommitmentMatches(
                for: target,
                in: store.commitments.filter { $0.status == "open" }
            )
            guard let best = matches.first?.commitment else {
                let packet = voiceOfflineResponsePacket(scenario: "commitment_no_match")
                setResponse(summary: packet?.summary ?? "No open commitment matched.", detail: packet?.detail ?? "Transcript capture was queued for sync.")
                return VoiceSubmitResult(
                    committedIntent: nil,
                    historyStatus: packet?.historyStatus ?? "capture_only",
                    threadID: nil,
                    errorMessage: fallbackErrorMessage(prefix: packet?.errorPrefix ?? "No local commitment match for offline queueing.", underlyingError: underlyingError)
                )
            }
            if isAmbiguousTopMatch(matches) {
                let options = matches.prefix(3).map { $0.commitment.text }.joined(separator: " | ")
                let packet = voiceOfflineResponsePacket(scenario: "commitment_ambiguous", options: options)
                setResponse(summary: packet?.summary ?? "Ambiguous commitment target.", detail: packet?.detail ?? "Could match: \(options)")
                return VoiceSubmitResult(
                    committedIntent: nil,
                    historyStatus: packet?.historyStatus ?? "needs_clarification",
                    threadID: nil,
                    errorMessage: fallbackErrorMessage(prefix: packet?.errorPrefix ?? "Commitment target was ambiguous.", underlyingError: underlyingError)
                )
            }
            if let packet = voiceQuickActionPacket(
                intent: intent,
                primaryText: primaryText,
                targetID: best.id
            ) {
                applyVoiceQuickActionPacket(packet, using: store.offlineStore)
            } else {
                store.offlineStore.enqueueCommitmentDone(id: best.id)
            }
            await store.refresh()
            let packet = voiceOfflineResponsePacket(scenario: "commitment_done_queued", matchedText: best.text)
            setResponse(summary: packet?.summary ?? "Commitment completion queued.", detail: packet?.detail ?? best.text)
            return VoiceSubmitResult(
                committedIntent: .commitmentDone,
                historyStatus: packet?.historyStatus ?? "queued",
                threadID: nil,
                errorMessage: fallbackErrorMessage(prefix: packet?.errorPrefix ?? "Commitment completion queued for backend replay.", underlyingError: underlyingError)
            )
        case .nudgeDone:
            guard let nudgeID = firstActionableNudgeID(from: store.nudges) else {
                let packet = voiceOfflineResponsePacket(scenario: "nudge_missing")
                setResponse(summary: packet?.summary ?? "No active nudge found.", detail: packet?.detail ?? "Transcript capture was queued for sync.")
                return VoiceSubmitResult(
                    committedIntent: nil,
                    historyStatus: packet?.historyStatus ?? "capture_only",
                    threadID: nil,
                    errorMessage: fallbackErrorMessage(prefix: packet?.errorPrefix ?? "No active nudge available for offline queueing.", underlyingError: underlyingError)
                )
            }
            if let packet = voiceQuickActionPacket(
                intent: intent,
                primaryText: primaryText,
                targetID: nudgeID
            ) {
                applyVoiceQuickActionPacket(packet, using: store.offlineStore)
            } else {
                store.offlineStore.enqueueNudgeDone(id: nudgeID)
            }
            await store.refresh()
            let packet = voiceOfflineResponsePacket(scenario: "nudge_done_queued")
            setResponse(summary: packet?.summary ?? "Top nudge resolution queued.", detail: packet?.detail)
            return VoiceSubmitResult(
                committedIntent: .nudgeDone,
                historyStatus: packet?.historyStatus ?? "queued",
                threadID: nil,
                errorMessage: fallbackErrorMessage(prefix: packet?.errorPrefix ?? "Top nudge resolution queued for backend replay.", underlyingError: underlyingError)
            )
        case .nudgeSnooze:
            guard let nudgeID = firstActionableNudgeID(from: store.nudges) else {
                let packet = voiceOfflineResponsePacket(scenario: "nudge_missing")
                setResponse(summary: packet?.summary ?? "No active nudge found.", detail: packet?.detail ?? "Transcript capture was queued for sync.")
                return VoiceSubmitResult(
                    committedIntent: nil,
                    historyStatus: packet?.historyStatus ?? "capture_only",
                    threadID: nil,
                    errorMessage: fallbackErrorMessage(prefix: packet?.errorPrefix ?? "No active nudge available for offline queueing.", underlyingError: underlyingError)
                )
            }
            let minutes = intent.minutes ?? 10
            if let packet = voiceQuickActionPacket(
                intent: intent,
                primaryText: primaryText,
                targetID: nudgeID
            ) {
                applyVoiceQuickActionPacket(packet, using: store.offlineStore)
            } else {
                store.offlineStore.enqueueNudgeSnooze(id: nudgeID, minutes: minutes)
            }
            await store.refresh()
            let packet = voiceOfflineResponsePacket(scenario: "nudge_snooze_queued", minutes: minutes)
            setResponse(summary: packet?.summary ?? "Top nudge snooze queued.", detail: packet?.detail ?? "\(minutes) minutes")
            return VoiceSubmitResult(
                committedIntent: .nudgeSnooze(minutes),
                historyStatus: packet?.historyStatus ?? "queued",
                threadID: nil,
                errorMessage: fallbackErrorMessage(prefix: packet?.errorPrefix ?? "Top nudge snooze queued for backend replay.", underlyingError: underlyingError)
            )
        case .morningBriefing, .currentSchedule, .queryNextCommitment:
            let cached = offlineCachedScheduleResponse(for: intent, offlineStore: store.offlineStore)
            setResponse(cached)
            return VoiceSubmitResult(
                committedIntent: intent,
                historyStatus: cached.summary.contains("Unavailable") ? "backend_required" : "answered_cached",
                threadID: nil,
                errorMessage: fallbackErrorMessage(prefix: "Showing cached backend schedule state only.", underlyingError: underlyingError)
            )
        case .behaviorSummary:
            let cached = offlineCachedBehaviorResponse(offlineStore: store.offlineStore)
            setResponse(cached)
            return VoiceSubmitResult(
                committedIntent: intent,
                historyStatus: cached.summary.contains("Unavailable") ? "backend_required" : "answered_cached",
                threadID: nil,
                errorMessage: fallbackErrorMessage(prefix: "Showing cached backend behavior summary only.", underlyingError: underlyingError)
            )
        case .queryNudges, .explainWhy, .overdueClose, .overdueReschedule, .overdueBackToInbox, .overdueTombstone:
            let packet = voiceOfflineResponsePacket(scenario: "backend_required_offline")
            setResponse(summary: packet?.summary ?? "Unavailable offline.", detail: packet?.detail ?? "This reply is backend-owned and is not synthesized from local Swift cache.")
            return VoiceSubmitResult(
                committedIntent: nil,
                historyStatus: packet?.historyStatus ?? "backend_required",
                threadID: nil,
                errorMessage: fallbackErrorMessage(prefix: packet?.errorPrefix ?? "Transcript capture queued, but this voice reply requires the backend route.", underlyingError: underlyingError)
            )
        case .commitmentCreate:
            return await submitViaQueuedShell(
                using: store,
                transcript: transcript,
                primaryText: primaryText,
                intent: intent
            )
        }
    }

    private func voiceQuickActionPacket(
        intent: VoiceIntent,
        primaryText: String,
        targetID: String?
    ) -> EmbeddedVoiceQuickActionPacket? {
        appEnvironment.embeddedBridge.voiceQuickActionBridge.packageVoiceQuickAction(
            intentStorageToken: intent.storageToken,
            primaryText: primaryText,
            targetID: targetID,
            minutes: intent.minutes
        )
    }

    private func voiceOfflineResponsePacket(
        scenario: String,
        primaryText: String? = nil,
        matchedText: String? = nil,
        options: String? = nil,
        minutes: Int? = nil,
        isReachable: Bool = false
    ) -> EmbeddedVoiceOfflineResponsePacket? {
        appEnvironment.embeddedBridge.voiceOfflineResponseBridge.prepareVoiceOfflineResponse(
            scenario: scenario,
            primaryText: primaryText,
            matchedText: matchedText,
            options: options,
            minutes: minutes,
            isReachable: isReachable
        )
    }

    private func voiceCachedQueryPacket(
        scenario: String,
        nextTitle: String? = nil,
        leaveBy: String? = nil,
        emptyMessage: String? = nil,
        cachedNowSummary: String? = nil,
        firstReason: String? = nil,
        nextCommitmentText: String? = nil,
        nextCommitmentDueAt: String? = nil,
        behaviorHeadline: String? = nil,
        behaviorReason: String? = nil
    ) -> EmbeddedVoiceCachedQueryPacket? {
        appEnvironment.embeddedBridge.voiceCachedQueryBridge.prepareVoiceCachedQueryResponse(
            scenario: scenario,
            nextTitle: nextTitle,
            leaveBy: leaveBy,
            emptyMessage: emptyMessage,
            cachedNowSummary: cachedNowSummary,
            firstReason: firstReason,
            nextCommitmentText: nextCommitmentText,
            nextCommitmentDueAt: nextCommitmentDueAt,
            behaviorHeadline: behaviorHeadline,
            behaviorReason: behaviorReason
        )
    }

    private func linkingFeedback(
        scenario: String,
        nodeDisplayName: String? = nil
    ) -> String? {
        appEnvironment.embeddedBridge.linkingFeedbackBridge.prepareLinkingFeedback(
            scenario: scenario,
            nodeDisplayName: nodeDisplayName
        )?.message
    }

    private func applyVoiceQuickActionPacket(_ packet: EmbeddedVoiceQuickActionPacket, using offlineStore: VelOfflineStore) {
        guard let kind = QueuedAction.Kind(rawValue: packet.queueKind) else { return }

        switch kind {
        case .captureCreate:
            offlineStore.enqueueCaptureCreate(text: packet.text ?? "")
        case .commitmentCreate:
            offlineStore.enqueueCommitmentCreate(text: packet.text ?? "")
        case .commitmentDone:
            guard let targetID = packet.targetID else { return }
            offlineStore.enqueueCommitmentDone(id: targetID)
        case .nudgeDone:
            guard let targetID = packet.targetID else { return }
            offlineStore.enqueueNudgeDone(id: targetID)
        case .nudgeSnooze:
            guard let targetID = packet.targetID else { return }
            offlineStore.enqueueNudgeSnooze(id: targetID, minutes: packet.minutes ?? 10)
        }
    }

    private func refreshBackendCaches(using store: VelClientStore) async {
        if let now = try? await store.client.now() {
            store.offlineStore.saveCachedNow(now)
        }
        if let morning = try? await store.client.activeDailyLoopSession(
            sessionDate: sessionDateForApple(),
            phase: .morningOverview
        ) {
            store.offlineStore.saveCachedDailyLoopSession(morning)
        } else {
            store.offlineStore.clearCachedDailyLoopSession(phase: .morningOverview)
        }
        if let standup = try? await store.client.activeDailyLoopSession(
            sessionDate: sessionDateForApple(),
            phase: .standup
        ) {
            store.offlineStore.saveCachedDailyLoopSession(standup)
        } else {
            store.offlineStore.clearCachedDailyLoopSession(phase: .standup)
        }
        if let behavior = try? await store.client.appleBehaviorSummary() {
            store.offlineStore.saveCachedAppleBehaviorSummary(behavior)
        }
    }

    private func setResponse(from response: AppleVoiceTurnResponseData, offlineStore: VelOfflineStore) {
        if let behaviorSummary = response.behavior_summary {
            offlineStore.saveCachedAppleBehaviorSummary(behaviorSummary)
        }

        let detailParts = response.queued_mutation.map(\.summary).flatMap { [$0] } ?? []
        let reasonParts = Array(response.reasons.prefix(2))
        let evidenceParts = response.evidence.prefix(2).map { "\($0.label): \($0.detail)" }
        let threadParts = response.thread_id.map { _ in ["Saved in Threads for follow-up."] } ?? []
        let detail = (detailParts + reasonParts + evidenceParts + threadParts)
            .filter { !$0.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }
            .joined(separator: " ")
        setResponse(summary: response.summary, detail: detail.isEmpty ? nil : detail)
    }

    private func offlineCachedScheduleResponse(
        for intent: VoiceIntent,
        offlineStore: VelOfflineStore
    ) -> VoiceResponse {
        guard let now = offlineStore.cachedNow() else {
            let packet = voiceCachedQueryPacket(scenario: "cached_now_missing")
            return VoiceResponse(
                summary: packet?.summary ?? "Unavailable offline.",
                detail: packet?.detail ?? "No cached backend /v1/now payload is available yet."
            )
        }

        switch intent.kind {
        case .morningBriefing, .currentSchedule:
            if let next = now.schedule.next_event {
                let leaveBy = next.leave_by_ts.map { "Leave by \(formatUnix($0))." }
                let packet = voiceCachedQueryPacket(
                    scenario: "schedule_with_event",
                    nextTitle: next.title,
                    leaveBy: leaveBy,
                    emptyMessage: now.schedule.empty_message,
                    cachedNowSummary: embeddedCachedNowSummary(from: now)
                )
                return VoiceResponse(
                    summary: packet?.summary ?? "Next event: \(next.title).",
                    detail: packet?.detail ?? leaveBy ?? embeddedCachedNowSummary(from: now) ?? now.schedule.empty_message
                )
            }
            let packet = voiceCachedQueryPacket(
                scenario: "schedule_empty",
                emptyMessage: now.schedule.empty_message,
                cachedNowSummary: embeddedCachedNowSummary(from: now),
                firstReason: now.reasons.first
            )
            return VoiceResponse(
                summary: packet?.summary ?? now.schedule.empty_message ?? "No upcoming schedule is cached.",
                detail: packet?.detail ?? embeddedCachedNowSummary(from: now) ?? now.reasons.first
            )
        case .queryNextCommitment:
            if let next = now.tasks.next_commitment {
                let packet = voiceCachedQueryPacket(
                    scenario: "next_commitment",
                    cachedNowSummary: embeddedCachedNowSummary(from: now),
                    nextCommitmentText: next.text,
                    nextCommitmentDueAt: next.due_at
                )
                return VoiceResponse(
                    summary: packet?.summary ?? "Next commitment: \(next.text).",
                    detail: packet?.detail ?? next.due_at ?? embeddedCachedNowSummary(from: now)
                )
            }
            let packet = voiceCachedQueryPacket(
                scenario: "next_commitment_empty",
                emptyMessage: now.schedule.empty_message,
                cachedNowSummary: embeddedCachedNowSummary(from: now)
            )
            return VoiceResponse(
                summary: packet?.summary ?? "No next commitment is cached.",
                detail: packet?.detail ?? embeddedCachedNowSummary(from: now) ?? now.schedule.empty_message
            )
        default:
            let packet = voiceCachedQueryPacket(scenario: "backend_unavailable")
            return VoiceResponse(
                summary: packet?.summary ?? "Unavailable offline.",
                detail: packet?.detail ?? "Reconnect to fetch a backend-owned reply."
            )
        }
    }

    private func embeddedCachedNowSummary(from now: NowData) -> String? {
        let parts = [
            "Mode: \(now.summary.mode.label)",
            now.schedule.next_event.map { "Next: \($0.title)" },
            "Attention: \(now.attention.state.label)"
        ]
        .compactMap { $0 }
        .map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }
        .filter { !$0.isEmpty }
        guard !parts.isEmpty else { return nil }
        return parts.joined(separator: " · ")
    }

    private func offlineCachedBehaviorResponse(offlineStore: VelOfflineStore) -> VoiceResponse {
        guard let summary = offlineStore.cachedAppleBehaviorSummary() else {
            let packet = voiceCachedQueryPacket(scenario: "behavior_missing")
            return VoiceResponse(
                summary: packet?.summary ?? "Unavailable offline.",
                detail: packet?.detail ?? "No cached backend behavior summary is available yet."
            )
        }
        let packet = voiceCachedQueryPacket(
            scenario: "behavior_cached",
            behaviorHeadline: summary.headline,
            behaviorReason: summary.reasons.first
        )
        return VoiceResponse(
            summary: packet?.summary ?? summary.headline,
            detail: packet?.detail ?? summary.reasons.first
        )
    }

    private func fallbackErrorMessage(prefix: String, underlyingError: Error?) -> String {
        if let underlyingError {
            return "\(prefix) \(underlyingError.localizedDescription)"
        }
        return prefix
    }

    private func appleProvenance(isOfflineFallback: Bool) -> AppleTurnProvenanceData {
        let timestamp = ISO8601DateFormatter().string(from: Date())
        return AppleTurnProvenanceData(
            source_device: "apple_ios",
            locale: Locale.current.identifier,
            transcript_origin: "speech_recognition",
            recorded_at: timestamp,
            offline_captured_at: isOfflineFallback ? timestamp : nil,
            queued_at: isOfflineFallback ? timestamp : nil
        )
    }

    private func voiceCapturePayload(transcript: String, intent: VoiceIntent) -> String {
        let trimmedTranscript = transcript.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedTranscript.isEmpty else { return "" }
        return appEnvironment.embeddedBridge.voiceCaptureBridge.prepareVoiceCapturePayload(
            transcript: trimmedTranscript,
            intentStorageToken: intent.storageToken
        )
    }

    private func persistCurrentTranscriptIfNeeded() {
        guard !didSaveCurrentSession else { return }
        let clean = transcript.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !clean.isEmpty else { return }
        didSaveCurrentSession = true
        appendHistoryEntry(
            transcript: clean,
            suggestedIntent: suggestedIntent,
            committedIntent: nil,
            status: "pending_review",
            threadID: nil
        )
        persistDraft()
    }

    private func appendHistoryEntry(
        transcript: String,
        suggestedIntent: VoiceIntent,
        committedIntent: VoiceIntent?,
        status: String,
        threadID: String?
    ) {
        let normalizedTranscript = transcript.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !normalizedTranscript.isEmpty else { return }

        if let first = history.first,
           first.transcript == normalizedTranscript,
           first.status == "pending_review"
        {
            history[0] = VoiceCaptureEntry(
                id: first.id,
                createdAt: first.createdAt,
                transcript: normalizedTranscript,
                suggestedIntent: suggestedIntent,
                committedIntent: committedIntent,
                status: status,
                threadID: threadID ?? first.threadID,
                mergedAt: first.mergedAt
            )
        } else {
            let entry = VoiceCaptureEntry(
                id: UUID(),
                createdAt: Date(),
                transcript: normalizedTranscript,
                suggestedIntent: suggestedIntent,
                committedIntent: committedIntent,
                status: status,
                threadID: threadID,
                mergedAt: nil
            )
            history.insert(entry, at: 0)
            history = Array(history.prefix(40))
        }
        saveHistory()
    }

    private func firstActionableNudgeID(from nudges: [NudgeData]) -> String? {
        nudges.first(where: { $0.state == "active" || $0.state == "snoozed" })?.nudge_id
    }

    private func loadHistory() {
        history = offlineStore.cachedVoiceContinuityHistory().compactMap { entry in
            guard let suggestedIntent = VoiceIntent(storageToken: entry.suggested_intent) else {
                return nil
            }
            let committedIntent = entry.committed_intent.flatMap(VoiceIntent.init(storageToken:))
            return VoiceCaptureEntry(
                id: entry.id,
                createdAt: entry.created_at,
                transcript: entry.transcript,
                suggestedIntent: suggestedIntent,
                committedIntent: committedIntent,
                status: entry.status,
                threadID: entry.thread_id,
                mergedAt: entry.merged_at
            )
        }
    }

    private func saveHistory() {
        let persisted = history.map { entry in
            let packet = appEnvironment.embeddedBridge.voiceContinuityBridge.prepareVoiceContinuityEntry(
                transcript: entry.transcript,
                suggestedIntentStorageToken: entry.suggestedIntent.storageToken,
                committedIntentStorageToken: entry.committedIntent?.storageToken,
                status: entry.status,
                threadID: entry.threadID
            )
            return AppleVoiceContinuityEntryData(
                id: entry.id,
                created_at: entry.createdAt,
                transcript: packet.transcript,
                suggested_intent: packet.suggestedIntentStorageToken,
                committed_intent: packet.committedIntentStorageToken,
                status: packet.status,
                thread_id: packet.threadID,
                merged_at: entry.mergedAt
            )
        }
        offlineStore.saveVoiceContinuityHistory(persisted)
    }

    func reconcileRecoveryState(using store: VelClientStore) {
        guard store.isReachable, store.pendingActionCount == 0 else { return }

        var didChange = false
        history = history.map { entry in
            guard entry.threadID == nil, entry.mergedAt == nil else { return entry }
            guard entry.status == "queued" || entry.status == "capture_only" else { return entry }

            didChange = true
            return VoiceCaptureEntry(
                id: entry.id,
                createdAt: entry.createdAt,
                transcript: entry.transcript,
                suggestedIntent: entry.suggestedIntent,
                committedIntent: entry.committedIntent,
                status: entry.status,
                threadID: nil,
                mergedAt: Date()
            )
        }

        if didChange {
            saveHistory()
        }
    }

    func continuitySummary(using store: VelClientStore) -> VoiceContinuitySummary? {
        let threadedTranscript = history.first(where: { $0.threadID != nil })?.transcript
        let pendingRecovery = history.filter { $0.mergedAt == nil && ($0.status == "queued" || $0.status == "capture_only") }
        let mergedTranscript = history.first(where: { $0.mergedAt != nil })?.transcript
        guard let packet = appEnvironment.embeddedBridge.voiceContinuitySummaryBridge.prepareVoiceContinuitySummary(
            draftExists: offlineStore.cachedVoiceDraft() != nil,
            threadedTranscript: threadedTranscript,
            pendingRecoveryCount: pendingRecovery.count,
            isReachable: store.isReachable,
            mergedTranscript: mergedTranscript
        ) else {
            return nil
        }

        return VoiceContinuitySummary(
            headline: packet.headline,
            detail: packet.detail
        )
    }

    private func restoreDraft() {
        guard let draft = offlineStore.cachedVoiceDraft(),
              !draft.transcript.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
        else {
            return
        }

        transcript = draft.transcript
        suggestedText = draft.suggested_text
        suggestedIntent = VoiceIntent(storageToken: draft.suggested_intent) ?? .capture
    }

    private func persistDraft() {
        let cleanTranscript = transcript.trimmingCharacters(in: .whitespacesAndNewlines)
        if cleanTranscript.isEmpty {
            offlineStore.clearVoiceDraft()
            return
        }

        let packet = appEnvironment.embeddedBridge.voiceContinuityBridge.prepareVoiceDraft(
            transcript: cleanTranscript,
            suggestedIntentStorageToken: suggestedIntent.storageToken,
            suggestedText: suggestedText.trimmingCharacters(in: .whitespacesAndNewlines)
        )

        offlineStore.saveVoiceDraft(
            AppleVoiceDraftData(
                transcript: packet.transcript,
                suggested_intent: packet.suggestedIntentStorageToken,
                suggested_text: packet.suggestedText
            )
        )
    }

    private static func mapSpeechPermission(_ status: SFSpeechRecognizerAuthorizationStatus) -> VoicePermissionState {
        switch status {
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

    private static func mapMicrophonePermission(_ status: AVAudioSession.RecordPermission) -> VoicePermissionState {
        switch status {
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

extension VoiceCaptureModel: AVSpeechSynthesizerDelegate {
    nonisolated func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didFinish utterance: AVSpeechUtterance) {
        Task { @MainActor [weak self] in
            self?.isAssistantPlaybackActive = false
        }
    }

    nonisolated func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didCancel utterance: AVSpeechUtterance) {
        Task { @MainActor [weak self] in
            self?.isAssistantPlaybackActive = false
        }
    }
}

private func formatUnix(_ timestamp: Int) -> String {
    let date = Date(timeIntervalSince1970: TimeInterval(timestamp))
    return formatDate(date)
}

private func nowTaskLaneItemIsOverdue(_ item: NowTaskLaneItemData) -> Bool {
    item.is_overdue == true
        || item.deadline_passed == true
        || item.due_label?.caseInsensitiveCompare("Overdue") == .orderedSame
        || item.deadline_label?.caseInsensitiveCompare("Overdue") == .orderedSame
}

private func formatDate(_ date: Date) -> String {
    let formatter = DateFormatter()
    formatter.dateStyle = .medium
    formatter.timeStyle = .short
    return formatter.string(from: date)
}

private func sessionDateForApple(_ date: Date = .now) -> String {
    let formatter = DateFormatter()
    formatter.calendar = Calendar(identifier: .gregorian)
    formatter.locale = Locale(identifier: "en_US_POSIX")
    formatter.dateFormat = "yyyy-MM-dd"
    return formatter.string(from: date)
}

private enum VoiceShortcutError: LocalizedError {
    case missingStandupSession

    var errorDescription: String? {
        switch self {
        case .missingStandupSession:
            return "Start standup before using overdue voice shortcuts."
        }
    }
}

private func overdueActionDisplayName(_ action: DailyLoopOverdueActionData) -> String {
    switch action {
    case .close:
        return "Close overdue"
    case .reschedule:
        return "Reschedule overdue"
    case .backToInbox:
        return "Back to inbox"
    case .tombstone:
        return "Delete overdue"
    }
}

private struct ProjectGroupSection: Identifiable {
    let id: String
    let title: String
    let projects: [ProjectRecordData]
}

private func projectGroups(from projects: [ProjectRecordData]) -> [ProjectGroupSection] {
    let groups: [(ProjectFamilyData, String)] = [
        (.personal, "Personal"),
        (.creative, "Creative"),
        (.work, "Work")
    ]

    return groups.compactMap { family, title in
        let matching = projects.filter { $0.family == family }
        guard !matching.isEmpty else { return nil }
        return ProjectGroupSection(id: title, title: title, projects: matching)
    }
}

private func dismissKeyboard() {
#if canImport(UIKit)
    UIApplication.shared.sendAction(#selector(UIResponder.resignFirstResponder), to: nil, from: nil, for: nil)
#endif
}

private struct TaskEditorSheetView: View {
    let mode: TaskEditorSheet
    @ObservedObject var store: VelClientStore
    let onComplete: () -> Void

    @Environment(\.dismiss) private var dismiss
    @State private var text: String
    @State private var project: String
    @State private var commitmentKind: String
    @State private var dueAt: Date
    @State private var hasDueDate: Bool
    @State private var statusMessage: String?
    @State private var isSaving = false

    init(
        mode: TaskEditorSheet,
        store: VelClientStore,
        onComplete: @escaping () -> Void
    ) {
        self.mode = mode
        self.store = store
        self.onComplete = onComplete

        let item: NowTaskLaneItemData
        switch mode {
        case .edit(let selectedItem):
            item = selectedItem
        }
        _text = State(initialValue: item.title ?? item.text)
        _project = State(initialValue: item.project ?? "")
        _commitmentKind = State(initialValue: "")
        _dueAt = State(initialValue: Self.date(from: item.due_at) ?? Date())
        _hasDueDate = State(initialValue: Self.date(from: item.due_at) != nil)
    }

    private var title: String {
        "Edit task"
    }

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    TextField("Task", text: $text, axis: .vertical)
                        .lineLimit(1...3)
                        .disabled(true)
                    Text("Text edits are disabled until the backend exposes task-title updates on the commitment contract.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }

                Section {
                    Toggle("Due date", isOn: $hasDueDate)
                    if hasDueDate {
                        DatePicker("Due", selection: $dueAt)
                    }
                    TextField("Project", text: $project)
                    TextField("Kind", text: $commitmentKind)
                }

                if let statusMessage {
                    Section {
                        Text(statusMessage)
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                }
            }
            .navigationTitle(title)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") {
                        dismiss()
                    }
                    .disabled(isSaving)
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button(isSaving ? "Saving" : "Save") {
                        Task { await save() }
                    }
                    .disabled(isSaving)
                }
            }
        }
    }

    @MainActor
    private func save() async {
        let cleanedProject = nilIfBlank(project)
        let cleanedKind = nilIfBlank(commitmentKind)
        let selectedDue = hasDueDate ? dueAt : nil

        isSaving = true
        defer { isSaving = false }

        switch mode {
        case .edit(let item):
            let didUpdate = await store.updateCommitmentTask(
                id: item.id,
                dueAt: selectedDue,
                project: cleanedProject,
                commitmentKind: cleanedKind
            )
            if didUpdate {
                onComplete()
                dismiss()
            } else {
                statusMessage = store.errorMessage ?? "Could not edit task."
            }
        }
    }

    private func nilIfBlank(_ value: String) -> String? {
        let trimmed = value.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmed.isEmpty ? nil : trimmed
    }

    private static func date(from value: String?) -> Date? {
        guard let value, !value.isEmpty else { return nil }
        return ISO8601DateFormatter().date(from: value)
    }
}

private var velSurfaceBackground: some View {
    LinearGradient(
        colors: [
            Color(uiColor: .systemGroupedBackground),
            Color(uiColor: .secondarySystemGroupedBackground)
        ],
        startPoint: .top,
        endPoint: .bottom
    )
    .ignoresSafeArea()
}

private extension View {
    @ViewBuilder
    func velCompactListStyle() -> some View {
        if #available(iOS 26.0, *) {
            self
                .listStyle(.plain)
                .listSectionSpacing(.compact)
                .contentMargins(.top, 0, for: .scrollContent)
                .environment(\.defaultMinListRowHeight, 44)
                .environment(\.defaultMinListHeaderHeight, 28)
                .scrollContentBackground(.hidden)
                .scrollDismissesKeyboard(.interactively)
                .background(velSurfaceBackground)
        } else if #available(iOS 17.0, *) {
            self
                .listStyle(.plain)
                .listSectionSpacing(.compact)
                .contentMargins(.top, 0, for: .scrollContent)
                .environment(\.defaultMinListRowHeight, 44)
                .environment(\.defaultMinListHeaderHeight, 28)
                .scrollContentBackground(.hidden)
                .scrollDismissesKeyboard(.interactively)
                .background(velSurfaceBackground)
        } else {
            self
                .listStyle(.plain)
                .environment(\.defaultMinListRowHeight, 44)
                .environment(\.defaultMinListHeaderHeight, 28)
                .background(Color(uiColor: .systemGroupedBackground))
        }
    }

    @ViewBuilder
    func scrollDismissesKeyboardIfAvailable() -> some View {
        if #available(iOS 16.0, *) {
            self.scrollDismissesKeyboard(.interactively)
        } else {
            self
        }
    }

    @ViewBuilder
    func velLiquidGlassContainer() -> some View {
        if #available(iOS 26.0, *) {
            GlassEffectContainer {
                self
                    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        } else {
            self
        }
    }

    @ViewBuilder
    func velActionButtonStyle() -> some View {
        if #available(iOS 26.0, *) {
            self.buttonStyle(.glass)
        } else {
            self.buttonStyle(.bordered)
        }
    }

    @ViewBuilder
    func velProminentActionButtonStyle() -> some View {
        if #available(iOS 26.0, *) {
            self
                .buttonStyle(.glassProminent)
                .buttonBorderShape(.roundedRectangle(radius: 14))
        } else {
            self
                .buttonStyle(.borderedProminent)
                .buttonBorderShape(.roundedRectangle(radius: 14))
        }
    }
}

#Preview {
    ContentView(
        appEnvironment: VelAppEnvironment.bootstrap(
            capabilities: FeatureCapabilityMapper.currentIOSDevice()
        )
    )
        .environmentObject(VelClientStore())
}
