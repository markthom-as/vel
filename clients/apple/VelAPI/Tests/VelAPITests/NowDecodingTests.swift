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
    }
}
