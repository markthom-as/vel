import Foundation

/// Presentation only. The daemon owns state, rank and scope; no client-side
/// authority or approval behavior is inferred from an ActionItem.
public enum InboxDataOrigin: Sendable, Equatable {
    case unavailable
    case cached
    case current

    public var label: String {
        switch self {
        case .unavailable: return "Inbox unavailable"
        case .cached: return "Cached inbox · not live"
        case .current: return "Inbox from daemon"
        }
    }
}

public enum InboxSemanticTone: Sendable, Equatable {
    case neutral, attention, blocked, review
}

public struct InboxPresentation: Sendable {
    public let items: [ActionItemData]
    public let origin: InboxDataOrigin

    public init(actionItems: [ActionItemData], origin: InboxDataOrigin) {
        self.origin = origin
        var seen = Set<String>()
        // Preserve backend order and canonical identity. Do not promote
        // Now-only or terminal items into an independently ranked Mac queue.
        items = actionItems.filter {
            $0.surface == .inbox && $0.state != .resolved && $0.state != .dismissed
                && seen.insert($0.id).inserted
        }
    }

    public var emptyLabel: String {
        switch origin {
        case .unavailable: return "Inbox has not been loaded."
        case .cached: return "No waiting items in the saved snapshot."
        case .current: return "No waiting items."
        }
    }
}

public extension ActionItemData {
    var inboxKindLabel: String {
        switch kind {
        case .next_step: return "Next step"
        case .intervention: return "Intervention"
        case .check_in: return "Check-in"
        case .review: return "Review"
        case .freshness: return "Freshness"
        case .blocked: return "Blocked"
        case .conflict: return "Conflict"
        case .linking: return "Linking"
        case .recovery: return "Recovery"
        }
    }

    var inboxStateLabel: String {
        switch state {
        case .active: return "Active"
        case .acknowledged: return "Acknowledged"
        case .resolved: return "Resolved"
        case .dismissed: return "Dismissed"
        case .snoozed: return "Snoozed"
        }
    }

    var inboxSymbol: String {
        // Blocker and blocked share the same semantic stop marker.
        if kind == .blocked { return "exclamationmark.octagon" }
        if state == .snoozed { return "clock" }
        switch kind {
        case .next_step: return "arrow.right.circle"
        case .intervention: return "exclamationmark.circle"
        case .check_in: return "checkmark.bubble"
        case .review: return "text.bubble"
        case .freshness: return "clock.arrow.circlepath"
        case .blocked: return "exclamationmark.octagon"
        case .conflict: return "arrow.triangle.branch"
        case .linking: return "link"
        case .recovery: return "arrow.counterclockwise"
        }
    }

    var inboxTone: InboxSemanticTone {
        if kind == .blocked { return .blocked }
        if state == .snoozed || kind == .intervention || kind == .conflict || kind == .freshness { return .attention }
        if kind == .review || kind == .check_in { return .review }
        return .neutral
    }

    /// Timestamp is server-authored. Parse both RFC3339 forms without
    /// inventing a local timestamp for malformed/future evidence.
    func inboxAge(now: Date = Date()) -> String? {
        let formatter = ISO8601DateFormatter()
        formatter.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        let timestamp = formatter.date(from: surfaced_at) ?? {
            formatter.formatOptions = [.withInternetDateTime]
            return formatter.date(from: surfaced_at)
        }()
        guard let timestamp else { return nil }
        let elapsed = now.timeIntervalSince(timestamp)
        guard elapsed.isFinite, elapsed >= 0 else { return nil }
        let minutes = Int(elapsed / 60)
        if minutes < 1 { return "Just now" }
        if minutes < 60 { return "\(minutes)m ago" }
        if minutes < 24 * 60 { return "\(minutes / 60)h ago" }
        return "\(minutes / (24 * 60))d ago"
    }
}
