import XCTest
@testable import VelAPI

final class NowDecodingTests: XCTestCase {
    func testNowDataDecodesURLDockedInputIntent() throws {
        let payload = """
        {
          "ok": true,
          "data": {
            "computed_at": 1777445213,
            "timezone": "America/Denver",
            "docked_input": {
              "supported_intents": ["task", "url", "question"],
              "day_thread_id": null,
              "raw_capture_thread_id": null
            },
            "task_lane": {
              "active": null,
              "pending": [],
              "active_items": [
                {
                  "id": "commit_active",
                  "task_kind": "commitment",
                  "text": "Ship route truth",
                  "title": "Ship route truth",
                  "description": "Keep local routes ahead of Tailscale.",
                  "tags": ["ios", "pairing"],
                  "state": "active",
                  "lane": "active",
                  "sort_order": 1,
                  "project": "Vel",
                  "primary_thread_id": "thread_1",
                  "due_at": "2026-04-29T18:00:00Z",
                  "deadline": null,
                  "due_label": "Today",
                  "is_overdue": false,
                  "deadline_label": null,
                  "deadline_passed": false
                }
              ],
              "next_up": [],
              "inbox": [
                {
                  "id": "task_inbox",
                  "task_kind": "task",
                  "text": "Review iOS lane grouping",
                  "state": "queued",
                  "project": null,
                  "primary_thread_id": null
                }
              ],
              "if_time_allows": [],
              "completed": [],
              "recent_completed": [],
              "overflow_count": 2
            },
            "progress": {
              "base_count": 31,
              "completed_count": 0,
              "backlog_count": 114,
              "completed_ratio": 0.0,
              "backlog_ratio": 3.6774193548
            },
            "summary": {
              "mode": {"key": "morning", "label": "Morning"},
              "phase": {"key": "engaged", "label": "Engaged"},
              "meds": {"key": "unknown", "label": "Unknown"},
              "risk": {"level": "low", "score": null, "label": "Low"}
            },
            "schedule": {
              "empty_message": null,
              "next_event": null,
              "upcoming_events": []
            },
            "tasks": {
              "todoist": [],
              "other_open": [],
              "next_commitment": null
            },
            "attention": {
              "state": {"key": "aligned", "label": "Aligned"},
              "drift": {"key": "none", "label": "None"},
              "severity": {"key": "low", "label": "Low"},
              "confidence": null,
              "reasons": []
            },
            "sources": {
              "git_activity": null,
              "health": null,
              "mood": null,
              "pain": null,
              "note_document": null,
              "assistant_message": null
            },
            "freshness": {
              "overall_status": "fresh",
              "sources": []
            },
            "action_items": [],
            "reasons": [],
            "debug": {
              "raw_context": {},
              "signals_used": [],
              "commitments_used": [],
              "risk_used": []
            }
          }
        }
        """.data(using: .utf8)!

        let envelope = try JSONDecoder().decode(APIEnvelope<NowData>.self, from: payload)

        XCTAssertEqual(envelope.data?.docked_input?.supported_intents, [.task, .url, .question])
        XCTAssertEqual(envelope.data?.task_lane?.active_items?.first?.title, "Ship route truth")
        XCTAssertEqual(envelope.data?.task_lane?.active_items?.first?.tags, ["ios", "pairing"])
        XCTAssertEqual(envelope.data?.task_lane?.inbox?.first?.text, "Review iOS lane grouping")
        XCTAssertEqual(envelope.data?.task_lane?.overflow_count, 2)
        XCTAssertEqual(envelope.data?.progress?.base_count, 31)
        XCTAssertEqual(envelope.data?.progress?.backlog_count, 114)
    }
}
