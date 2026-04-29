import XCTest
@testable import VelAPI

final class CompanionTrustStoreTests: XCTestCase {
    func testPhoneIdentityIsStableAndPhoneOwned() throws {
        let storage = InMemoryCompanionSecureStorage()
        let store = VelCompanionTrustStore(storage: storage)

        let first = try store.loadOrCreatePhoneIdentity(
            deviceClass: "iPhone",
            displayName: "Jove's iPhone"
        )
        let second = try store.loadOrCreatePhoneIdentity(
            deviceClass: "iPhone",
            displayName: "Ignored"
        )

        XCTAssertEqual(first, second)
        XCTAssertTrue(first.node_id.hasPrefix("phone_iphone_"))
        XCTAssertEqual(first.node_display_name, "Jove's iPhone")
        XCTAssertEqual(first.companion_kind, .phone)
    }

    func testTrustedAuthorityPersistsBootstrapWithAllRoutes() throws {
        let storage = InMemoryCompanionSecureStorage()
        let store = VelCompanionTrustStore(storage: storage)
        let artifact = TrustBootstrapArtifactData(
            artifact_id: "tba_1",
            trusted_node_id: "desktop_corvid",
            trusted_node_display_name: "Corvid",
            scopes: LinkScopeData(
                read_context: true,
                write_safe_actions: true,
                execute_repo_tasks: false
            ),
            preferred_transport_hint: "tailscale",
            endpoints: [
                TrustedNodeEndpointData(
                    kind: "tailscale",
                    base_url: "http://desktop.tailnet.ts.net:4130",
                    last_seen_at: nil,
                    advertised: true
                ),
                TrustedNodeEndpointData(
                    kind: "lan",
                    base_url: "http://192.168.1.20:4130",
                    last_seen_at: nil,
                    advertised: true
                ),
                TrustedNodeEndpointData(
                    kind: "localhost",
                    base_url: "http://127.0.0.1:4130",
                    last_seen_at: nil,
                    advertised: true
                ),
            ],
            issued_at: "2026-04-28T00:00:00Z",
            expires_at: "2026-04-28T00:15:00Z"
        )

        let trusted = try store.saveTrustedAuthority(from: artifact)

        XCTAssertEqual(trusted.authority_node_id, "desktop_corvid")
        XCTAssertEqual(try store.trustedAuthority()?.bootstrap_artifact.endpoints.count, 3)
        XCTAssertEqual(
            try store.trustedAuthority()?.bootstrap_artifact.endpoints.map(\.base_url),
            [
                "http://desktop.tailnet.ts.net:4130",
                "http://192.168.1.20:4130",
                "http://127.0.0.1:4130",
            ]
        )
    }

    func testCompanionEnrollmentRequestEncodesExplicitPhoneIdentity() throws {
        let request = CompanionEnrollmentRedeemRequestData(
            token_code: "VEL-PAIR-123",
            companion_node_id: "phone_iphone_7f3a9c2d",
            companion_display_name: "Jove's iPhone",
            companion_kind: .phone,
            requested_scopes: LinkScopeData(
                read_context: true,
                write_safe_actions: true,
                execute_repo_tasks: false
            )
        )

        let value = try JSONSerialization.jsonObject(
            with: JSONEncoder().encode(request)
        ) as? [String: Any]

        XCTAssertEqual(value?["companion_node_id"] as? String, "phone_iphone_7f3a9c2d")
        XCTAssertEqual(value?["companion_kind"] as? String, "phone")
    }

    func testLinkedNodeDefaultsToAuthorityForOlderCachedPayloads() throws {
        let data = """
        {
          "node_id": "desktop_corvid",
          "node_display_name": "Corvid",
          "status": "linked",
          "scopes": {
            "read_context": true,
            "write_safe_actions": false,
            "execute_repo_tasks": false
          },
          "linked_at": "2026-04-28T00:00:00Z",
          "last_seen_at": null,
          "transport_hint": "tailscale",
          "sync_base_url": "http://desktop.tailnet.ts.net:4130",
          "tailscale_base_url": "http://desktop.tailnet.ts.net:4130",
          "lan_base_url": null,
          "localhost_base_url": null,
          "public_base_url": null
        }
        """.data(using: .utf8)!

        let linked = try JSONDecoder().decode(LinkedNodeData.self, from: data)

        XCTAssertEqual(linked.node_class, .authority)
    }
}
