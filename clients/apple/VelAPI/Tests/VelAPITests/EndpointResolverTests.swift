import XCTest
@testable import VelAPI

final class EndpointResolverTests: XCTestCase {
    func testCandidateBaseURLsPreferLocalRoutesThenDiscoveredThenTailscale() {
        let suiteName = "VelEndpointResolverTests.candidates.\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suiteName)!
        defaults.removePersistentDomain(forName: suiteName)
        defaults.set("https://tail.example.ts.net:4130", forKey: "tailscale_base_url")
        defaults.set("http://192.168.1.44:4130", forKey: "lan_base_url")
        defaults.set([
            "http://192.168.1.55:4130",
            "http://192.168.1.44:4130",
            "http://192.168.1.56:4130",
        ], forKey: "vel_discovered_base_urls")

        let candidates = VelEndpointResolver.candidateBaseURLs(
            explicitBaseURL: URL(string: "https://explicit.example.com")!,
            userDefaults: defaults
        )

        XCTAssertEqual(
            candidates.map(\.absoluteString),
            [
                "https://explicit.example.com",
                "http://192.168.1.44:4130",
                "http://192.168.1.55:4130",
                "http://192.168.1.56:4130",
                "https://tail.example.ts.net:4130",
            ]
        )
    }

    func testSaveDiscoveredBaseURLsPrependsNewValuesAndCapsHistory() {
        let suiteName = "VelEndpointResolverTests.persisted.\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suiteName)!
        defaults.removePersistentDomain(forName: suiteName)
        let existing = (1...12).compactMap { URL(string: "http://192.168.1.\($0):4130") }
        VelEndpointResolver.saveDiscoveredBaseURLs(existing, userDefaults: defaults)

        VelEndpointResolver.saveDiscoveredBaseURLs([
            URL(string: "http://192.168.1.99:4130")!,
            URL(string: "http://192.168.1.3:4130")!,
        ], userDefaults: defaults)

        XCTAssertEqual(
            VelEndpointResolver.discoveredBaseURLs(userDefaults: defaults).map(\.absoluteString),
            [
                "http://192.168.1.99:4130",
                "http://192.168.1.3:4130",
                "http://192.168.1.1:4130",
                "http://192.168.1.2:4130",
                "http://192.168.1.4:4130",
                "http://192.168.1.5:4130",
            ]
        )
    }

    func testCandidateBaseURLsOnlyUsesRecentDiscoveredValues() {
        let suiteName = "VelEndpointResolverTests.candidateCap.\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suiteName)!
        defaults.removePersistentDomain(forName: suiteName)
        defaults.set((1...6).map { "http://192.168.1.\($0):4130" }, forKey: "vel_discovered_base_urls")

        let candidates = VelEndpointResolver.candidateBaseURLs(userDefaults: defaults)

        XCTAssertEqual(
            candidates.map(\.absoluteString),
            [
                "http://192.168.1.1:4130",
                "http://192.168.1.2:4130",
                "http://192.168.1.3:4130",
                "http://192.168.1.4:4130",
            ]
        )
    }

    func testCandidateBaseURLsIncludesSimulatorLoopbackByDefault() {
        let suiteName = "VelEndpointResolverTests.loopbackDefault.\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suiteName)!
        defaults.removePersistentDomain(forName: suiteName)

        let candidates = VelEndpointResolver.candidateBaseURLs(userDefaults: defaults)

        XCTAssertEqual(
            candidates.map(\.absoluteString),
            expectedLoopbackFallbacks()
        )
    }

    func testCandidateBaseURLsCanDisableSimulatorLoopback() {
        let suiteName = "VelEndpointResolverTests.loopbackDisabled.\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suiteName)!
        defaults.removePersistentDomain(forName: suiteName)
        defaults.set(false, forKey: "vel_enable_simulator_loopback")

        let candidates = VelEndpointResolver.candidateBaseURLs(userDefaults: defaults)

        XCTAssertEqual(candidates.map(\.absoluteString), [])
    }

    func testRemoveDiscoveredBaseURLsPrunesFailedCachedRoutes() {
        let suiteName = "VelEndpointResolverTests.prune.\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suiteName)!
        defaults.removePersistentDomain(forName: suiteName)
        VelEndpointResolver.saveDiscoveredBaseURLs([
            URL(string: "http://192.168.1.55:4130")!,
            URL(string: "http://192.168.1.56:4130")!,
            URL(string: "http://192.168.1.57:4130")!,
        ], userDefaults: defaults)

        VelEndpointResolver.removeDiscoveredBaseURLs([
            URL(string: "http://192.168.1.56:4130")!,
            URL(string: "http://192.168.1.99:4130")!,
        ], userDefaults: defaults)

        XCTAssertEqual(
            VelEndpointResolver.discoveredBaseURLs(userDefaults: defaults).map(\.absoluteString),
            [
                "http://192.168.1.55:4130",
                "http://192.168.1.57:4130",
            ]
        )
    }

    func testHTTPDiscoveryProbeBaseURLsUsesTargetedSeedsByDefault() {
        let suiteName = "VelEndpointResolverTests.targetedHTTP.\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suiteName)!
        defaults.removePersistentDomain(forName: suiteName)
        defaults.set("http://192.168.1.66:4130", forKey: "vel_lan_base_url")
        defaults.set("http://desktop.example.ts.net:8443", forKey: "vel_tailscale_url")
        defaults.set([
            "http://192.168.1.70:4130",
        ], forKey: "vel_discovered_base_urls")

        let probes = VelEndpointResolver.httpDiscoveryProbeBaseURLs(userDefaults: defaults)

        XCTAssertEqual(
            probes.map(\.absoluteString),
            [
                "http://192.168.1.66:4130",
                "http://192.168.1.66:8443",
                "http://192.168.1.70:4130",
                "http://192.168.1.70:8443",
                "http://desktop.example.ts.net:4130",
                "http://desktop.example.ts.net:8443",
            ]
        )
    }

    func testHTTPDiscoveryProbeBaseURLsDoesNotSweepSubnetWithoutDebugFlag() {
        let suiteName = "VelEndpointResolverTests.noSweep.\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suiteName)!
        defaults.removePersistentDomain(forName: suiteName)

        XCTAssertEqual(VelEndpointResolver.httpDiscoveryProbeBaseURLs(userDefaults: defaults), [])
    }

    func testReplaceDiscoveredBaseURLsClearsStaleValues() {
        let suiteName = "VelEndpointResolverTests.replace.\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suiteName)!
        defaults.removePersistentDomain(forName: suiteName)
        VelEndpointResolver.saveDiscoveredBaseURLs([
            URL(string: "http://192.168.1.55:4130")!,
            URL(string: "http://192.168.1.56:4130")!,
        ], userDefaults: defaults)

        VelEndpointResolver.replaceDiscoveredBaseURLs([
            URL(string: "http://192.168.1.99:4130")!,
            URL(string: "http://127.0.0.1:4130")!,
            URL(string: "http://192.168.1.99:4130")!,
        ], userDefaults: defaults)

        XCTAssertEqual(
            VelEndpointResolver.discoveredBaseURLs(userDefaults: defaults).map(\.absoluteString),
            ["http://192.168.1.99:4130"]
        )
    }

    func testClearDiscoveredBaseURLsRemovesCachedValues() {
        let suiteName = "VelEndpointResolverTests.clear.\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suiteName)!
        defaults.removePersistentDomain(forName: suiteName)
        VelEndpointResolver.saveDiscoveredBaseURLs([
            URL(string: "http://192.168.1.55:4130")!,
        ], userDefaults: defaults)

        VelEndpointResolver.clearDiscoveredBaseURLs(userDefaults: defaults)

        XCTAssertEqual(VelEndpointResolver.discoveredBaseURLs(userDefaults: defaults), [])
    }

    func testFirstNonLoopbackBaseURLSkipsPhoneLocalhostRoutes() {
        let routes = [
            URL(string: "http://127.0.0.1:4130")!,
            URL(string: "http://localhost:4130")!,
            URL(string: "http://192.168.1.20:4130")!,
        ]
        let preferred = VelEndpointResolver.firstNonLoopbackBaseURL(routes)

        XCTAssertEqual(preferred?.absoluteString, "http://192.168.1.20:4130")
        XCTAssertEqual(
            VelEndpointResolver.nonLoopbackBaseURLs(routes).map(\.absoluteString),
            ["http://192.168.1.20:4130"]
        )
    }

    func testPhonePairingBaseURLsPreferLANBeforeTailscale() {
        let routes = [
            URL(string: "http://joves-macbook-pro.ghost-neon.ts.net:4130")!,
            URL(string: "http://127.0.0.1:4130")!,
            URL(string: "http://192.168.1.20:4130")!,
        ]

        XCTAssertEqual(
            VelEndpointResolver.phonePairingBaseURLs(routes).map(\.absoluteString),
            [
                "http://192.168.1.20:4130",
                "http://joves-macbook-pro.ghost-neon.ts.net:4130",
            ]
        )
    }

    func testPhonePairingBaseURLsKeepUsefulFallbacksAfterLAN() {
        let routes = [
            URL(string: "http://desktop.tailnet.ts.net:4130")!,
            URL(string: "http://127.0.0.1:4130")!,
            URL(string: "https://desktop.example.com:4130")!,
            URL(string: "http://10.0.0.24:4130")!,
            URL(string: "http://192.168.1.20:4130")!,
        ]

        XCTAssertEqual(
            VelEndpointResolver.phonePairingBaseURLs(routes).map(\.absoluteString),
            [
                "http://10.0.0.24:4130",
                "http://192.168.1.20:4130",
                "https://desktop.example.com:4130",
                "http://desktop.tailnet.ts.net:4130",
            ]
        )
    }

    private func expectedLoopbackFallbacks() -> [String] {
        #if targetEnvironment(simulator)
        return [
            "http://127.0.0.1:4130",
            "http://localhost:4130",
        ]
        #else
        return []
        #endif
    }
}
