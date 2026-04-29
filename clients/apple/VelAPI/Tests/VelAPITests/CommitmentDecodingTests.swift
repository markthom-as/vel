import XCTest
@testable import VelAPI

final class CommitmentDecodingTests: XCTestCase {
    func testCommitmentDecodesStringDueAt() throws {
        let payload = """
        {
          "id": "com_1",
          "text": "Follow up",
          "status": "open",
          "due_at": "2026-04-29T07:00:00Z",
          "project": "personal",
          "commitment_kind": "task"
        }
        """.data(using: .utf8)!

        let commitment = try JSONDecoder().decode(CommitmentData.self, from: payload)

        XCTAssertEqual(commitment.due_at, 1_777_446_000)
    }
}
