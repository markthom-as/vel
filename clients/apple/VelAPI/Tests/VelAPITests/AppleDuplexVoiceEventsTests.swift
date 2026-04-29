import XCTest
@testable import VelAPI

#if canImport(FoundationNetworking)
import FoundationNetworking
#endif

final class AppleDuplexVoiceEventsTests: XCTestCase {
    override func tearDown() {
        AppleDuplexVoiceMockURLProtocol.handler = nil
        super.tearDown()
    }

    func testVelClientPostsTaggedDuplexVoiceEvents() async throws {
        let config = URLSessionConfiguration.ephemeral
        config.protocolClasses = [AppleDuplexVoiceMockURLProtocol.self]
        let client = VelClient(
            baseURL: URL(string: "http://localhost:4130")!,
            session: URLSession(configuration: config),
            configuration: VelClientConfiguration(operatorToken: "operator-secret")
        )

        AppleDuplexVoiceMockURLProtocol.handler = { request in
            XCTAssertEqual(request.httpMethod, "POST")
            XCTAssertEqual(request.url?.path, "/v1/apple/voice/duplex/events")
            XCTAssertEqual(request.value(forHTTPHeaderField: "x-vel-operator-token"), "operator-secret")

            let payload = try XCTUnwrap(jsonObject(from: request))
            let events = try XCTUnwrap(payload["events"] as? [[String: Any]])
            XCTAssertEqual(events.count, 3)
            XCTAssertEqual(events[0]["type"] as? String, "start_listening")
            XCTAssertEqual(events[0]["surface"] as? String, "ios")
            XCTAssertEqual(events[0]["conversation_id"] as? String, "conv_ios_duplex")
            XCTAssertEqual(events[1]["type"] as? String, "audio_input")
            let buffer = try XCTUnwrap(events[1]["buffer"] as? [String: Any])
            XCTAssertEqual(buffer["sequence_id"] as? Int, 7)
            XCTAssertEqual(buffer["frame_count"] as? Int, 480)
            XCTAssertEqual(events[2]["type"] as? String, "barge_in")

            let response = HTTPURLResponse(
                url: request.url!,
                statusCode: 200,
                httpVersion: nil,
                headerFields: ["Content-Type": "application/json"]
            )!
            return (
                response,
                Data(
                    """
                    {
                      "ok": true,
                      "data": {
                        "state": {
                          "turn_state": "interrupted",
                          "surface": "ios",
                          "conversation_id": "conv_ios_duplex",
                          "interrupted_generation": 1
                        },
                        "transitions": [],
                        "requires_output_flush": true
                      },
                      "meta": { "request_id": "req_duplex" }
                    }
                    """.utf8
                )
            )
        }

        let response = try await client.appleDuplexVoiceEvents(
            AppleDuplexVoiceEventsRequestData(events: [
                .startListening(surface: .ios, conversationID: "conv_ios_duplex"),
                .audioInput(
                    buffer: SpeechAudioBufferDescriptorData(
                        sequenceID: 7,
                        frameCount: 480,
                        format: SpeechAudioFormatData(
                            sampleRateHz: 16_000,
                            channels: 1,
                            sampleFormat: .pcm16
                        )
                    )
                ),
                .bargeIn
            ])
        )

        XCTAssertEqual(response.state.turn_state, .interrupted)
        XCTAssertEqual(response.state.conversation_id, "conv_ios_duplex")
        XCTAssertEqual(response.state.interrupted_generation, 1)
        XCTAssertTrue(response.requires_output_flush)
    }
}

private func jsonObject(from requestBody: Data?) -> [String: Any]? {
    guard let requestBody, !requestBody.isEmpty else { return nil }
    return (try? JSONSerialization.jsonObject(with: requestBody)) as? [String: Any]
}

private func jsonObject(from request: URLRequest) -> [String: Any]? {
    if let payload = jsonObject(from: request.httpBody) {
        return payload
    }
    guard let stream = request.httpBodyStream else { return nil }
    let data = Data(reading: stream)
    return jsonObject(from: data)
}

private extension Data {
    init(reading stream: InputStream) {
        self.init()
        stream.open()
        defer { stream.close() }

        let bufferSize = 1024
        let buffer = UnsafeMutablePointer<UInt8>.allocate(capacity: bufferSize)
        defer { buffer.deallocate() }

        while stream.hasBytesAvailable {
            let readCount = stream.read(buffer, maxLength: bufferSize)
            guard readCount > 0 else { break }
            append(buffer, count: readCount)
        }
    }
}

private final class AppleDuplexVoiceMockURLProtocol: URLProtocol {
    static var handler: ((URLRequest) throws -> (HTTPURLResponse, Data))?

    override class func canInit(with request: URLRequest) -> Bool {
        true
    }

    override class func canonicalRequest(for request: URLRequest) -> URLRequest {
        request
    }

    override func startLoading() {
        guard let handler = Self.handler else {
            client?.urlProtocol(self, didFailWithError: URLError(.badServerResponse))
            return
        }

        do {
            let (response, data) = try handler(request)
            client?.urlProtocol(self, didReceive: response, cacheStoragePolicy: .notAllowed)
            client?.urlProtocol(self, didLoad: data)
            client?.urlProtocolDidFinishLoading(self)
        } catch {
            client?.urlProtocol(self, didFailWithError: error)
        }
    }

    override func stopLoading() {}
}
