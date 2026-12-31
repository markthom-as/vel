import Foundation
import XCTest
@testable import VelAPI
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif

final class ConversationViewContextTests: XCTestCase {
    func testExplicitExactContextAndDefaultOmission() throws {
        let draft = try XCTUnwrap(ConversationViewContextDraft(conversationID: "conv_thread_1", updatedAt: 123456))
        let request = AssistantEntryRequestData(text: "Question", conversationID: "conv_thread_1", viewContext: draft)
        let encoded = try JSONEncoder().encode(request)
        let payload = try XCTUnwrap(JSONSerialization.jsonObject(with: encoded) as? [String: Any])
        let attachments = try XCTUnwrap(payload["attachments"] as? [[String: Any]])
        XCTAssertEqual(attachments.count, 1)
        let attachment = try XCTUnwrap(attachments.first)
        XCTAssertEqual(attachment["kind"] as? String, "markdown")
        XCTAssertEqual(attachment["mime_type"] as? String, "application/json")
        XCTAssertNil(attachment["object_id"])
        let metadata = try XCTUnwrap(attachment["metadata"] as? [String: Any])
        XCTAssertEqual(metadata["schema"] as? String, "vel.view-context.v1")
        XCTAssertEqual(metadata["view"] as? String, "threads")
        XCTAssertEqual(metadata["authority"] as? Bool, false)
        XCTAssertEqual(metadata["execution"] as? Bool, false)
        let selected = try XCTUnwrap(metadata["selected"] as? [String: Any])
        XCTAssertEqual(selected["id"] as? String, "conv_thread_1")
        XCTAssertEqual(selected["revision"] as? String, "123456")
        XCTAssertEqual(selected["revision_kind"] as? String, "updated_at")
        XCTAssertTrue(selected["project_id"] is NSNull)
        XCTAssertEqual(Set(selected.keys), Set(["type", "id", "revision", "revision_kind", "project_id"]))
        XCTAssertTrue(request.attachments != nil)

        for id: String? in [nil, "conv_other"] {
            let invalid = AssistantEntryRequestData(text: "Question", conversationID: id, viewContext: draft)
            let json = try XCTUnwrap(JSONSerialization.jsonObject(with: JSONEncoder().encode(invalid)) as? [String: Any])
            XCTAssertNil(json["attachments"])
        }
        // Explicit discard is an absent draft; original paths retain their wire shape.
        let discarded = AssistantEntryRequestData(text: "Question", conversationID: "conv_thread_1")
        let plain = try XCTUnwrap(JSONSerialization.jsonObject(with: JSONEncoder().encode(discarded)) as? [String: Any])
        XCTAssertEqual(Set(plain.keys), Set(["text", "conversation_id"]))
    }

    func testRouteProbeCannotRebindAnAttachedDraft() throws {
        let a = URL(string: "https://first.example.invalid")!
        let b = URL(string: "https://probe.example.invalid")!
        let route = try XCTUnwrap(ConversationViewContextRoute(
            publishedBaseURL: a.absoluteString, clientBaseURL: a,
            isReachable: true, isSyncing: false, isCompanion: false))
        let client = VelClient(baseURL: a)
        let pinned = try XCTUnwrap(client.threadContextClient(for: route))
        client.baseURL = b // refresh probing a candidate before publishing it
        XCTAssertNil(ConversationViewContextRoute(
            publishedBaseURL: a.absoluteString, clientBaseURL: b,
            isReachable: true, isSyncing: true, isCompanion: false))
        XCTAssertNil(ConversationViewContextRoute(
            publishedBaseURL: a.absoluteString, clientBaseURL: b,
            isReachable: true, isSyncing: false, isCompanion: false))
        XCTAssertNil(client.threadContextClient(for: route))
        XCTAssertEqual(pinned.baseURL, a)
        let confirmedOther = ConversationViewContextRoute(
            publishedBaseURL: b.absoluteString, clientBaseURL: b,
            isReachable: true, isSyncing: false, isCompanion: false)
        XCTAssertNotEqual(confirmedOther, route)
    }

    func testObservedRevisionMustStillMatch() throws {
        let draft = try XCTUnwrap(ConversationViewContextDraft(conversationID: "conv_thread_1", updatedAt: 123456))
        XCTAssertTrue(draft.matches(conversationID: "conv_thread_1", updatedAt: 123456))
        XCTAssertFalse(draft.matches(conversationID: "conv_thread_1", updatedAt: 123457))
        XCTAssertFalse(draft.matches(conversationID: "conv_thread_2", updatedAt: 123456))
        XCTAssertFalse(draft.matches(conversationID: nil, updatedAt: nil))
        XCTAssertNil(ConversationViewContextDraft(conversationID: "conv/thread", updatedAt: 1))
        XCTAssertNil(ConversationViewContextDraft(conversationID: "conv_thread_1", updatedAt: 0))
    }
}
