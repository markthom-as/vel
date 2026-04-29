import XCTest
@testable import VelAPI

final class ActionItemDecodingTests: XCTestCase {
    func testActionItemDecodesRecoveryKind() throws {
        let payload = """
        {
          "id": "act_recovery",
          "surface": "now",
          "kind": "recovery",
          "title": "Recovery",
          "summary": "A recovery action is available.",
          "project_id": null,
          "state": "active",
          "rank": 1,
          "surfaced_at": "2026-04-29T07:00:00Z",
          "snoozed_until": null,
          "evidence": []
        }
        """.data(using: .utf8)!

        let action = try JSONDecoder().decode(ActionItemData.self, from: payload)

        XCTAssertEqual(action.kind, .recovery)
    }
}
