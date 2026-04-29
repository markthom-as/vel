import XCTest
@testable import VelEmbeddedBridge

final class NoopEmbeddedLinkingSettingsBridgeTests: XCTestCase {
    func testNormalizesLongPairingKeyWithoutTruncating() {
        let bridge = NoopEmbeddedLinkingSettingsBridge()

        XCTAssertEqual(
            bridge.normalizePairingTokenInput("VEL-3AB8-A12C-1B69-40C6-AF36-EA1E-B56F-5109"),
            "VEL-3AB8-A12C-1B69-40C6-AF36-EA1E-B56F-5109"
        )
    }

    func testExtractsPairingKeyFromScannedURL() {
        let bridge = NoopEmbeddedLinkingSettingsBridge()

        XCTAssertEqual(
            bridge.normalizePairingTokenInput("vel://pair?url=http%3A%2F%2F192.168.1.66%3A4130&key=VEL-3AB8-A12C-1B69-40C6-AF36-EA1E-B56F-5109"),
            "VEL-3AB8-A12C-1B69-40C6-AF36-EA1E-B56F-5109"
        )
    }

    func testPreservesShortPairingCodeFormatting() {
        let bridge = NoopEmbeddedLinkingSettingsBridge()

        XCTAssertEqual(bridge.normalizePairingTokenInput("abc123"), "ABC-123")
    }
}
