import XCTest
@testable import VelAPI

final class InboxPresentationTests: XCTestCase {
    private func item(_ id: String, surface: String = "inbox", kind: String = "review",
                      state: String = "active", rank: Int = 8, timestamp: String = "2026-12-30T12:00:00.000Z") throws -> ActionItemData {
        let json = """
        {"id":"\(id)","surface":"\(surface)","kind":"\(kind)","title":"Feedback","summary":"Review source",
         "project_id":null,"state":"\(state)","rank":\(rank),"surfaced_at":"\(timestamp)","snoozed_until":null,"evidence":[]}
        """
        return try JSONDecoder().decode(ActionItemData.self, from: Data(json.utf8))
    }

    func testBackendOrderAndStateNotClientRanking() throws {
        let blocked = try item("blocked", kind: "blocked", rank: 9)
        let snoozed = try item("snoozed", state: "snoozed", rank: 1)
        let other = try item("now", surface: "now")
        let resolved = try item("done", state: "resolved")
        let presentation = InboxPresentation(actionItems: [blocked, other, snoozed, resolved, blocked], origin: .cached)
        XCTAssertEqual(presentation.items.map(\.id), ["blocked", "snoozed"])
        XCTAssertEqual(presentation.origin.label, "Cached inbox · not live")
        XCTAssertEqual(blocked.inboxSymbol, "exclamationmark.octagon")
        XCTAssertEqual(blocked.inboxTone, .blocked)
        XCTAssertEqual(snoozed.inboxStateLabel, "Snoozed")
        XCTAssertEqual(snoozed.inboxTone, .attention)
    }

    func testCheckInWireKindRoundTripsAndPresents() throws {
        let checkIn = try item("check-in", kind: "check_in")
        XCTAssertEqual(checkIn.kind, .check_in)
        XCTAssertEqual(checkIn.inboxKindLabel, "Check-in")
        XCTAssertEqual(checkIn.inboxSymbol, "checkmark.bubble")
        XCTAssertEqual(checkIn.inboxTone, .review)
        let decoded = try JSONDecoder().decode(ActionItemData.self, from: JSONEncoder().encode(checkIn))
        XCTAssertEqual(decoded.kind, .check_in)
        XCTAssertEqual(InboxPresentation(actionItems: [decoded], origin: .current).items.map(\.id), ["check-in"])
    }

    func testAgeAndEmptyStateAreHonest() throws {
        let now = ISO8601DateFormatter().date(from: "2026-12-30T13:00:00Z")!
        XCTAssertEqual(try item("a").inboxAge(now: now), "1h ago")
        XCTAssertNil(try item("b", timestamp: "not a date").inboxAge(now: now))
        XCTAssertNil(try item("c", timestamp: "2026-12-30T14:00:00Z").inboxAge(now: now))
        XCTAssertEqual(InboxPresentation(actionItems: [], origin: .current).emptyLabel, "No waiting items.")
        XCTAssertEqual(InboxPresentation(actionItems: [], origin: .unavailable).emptyLabel, "Inbox has not been loaded.")
    }
}
