import Foundation
import Security

public struct PhoneCompanionIdentityData: Codable, Sendable, Equatable {
    public let node_id: String
    public let node_display_name: String
    public let companion_kind: LinkedNodeClassData

    public init(
        node_id: String,
        node_display_name: String,
        companion_kind: LinkedNodeClassData
    ) {
        self.node_id = node_id
        self.node_display_name = node_display_name
        self.companion_kind = companion_kind
    }
}

public struct TrustedAuthorityStateData: Codable, Sendable {
    public let authority_node_id: String
    public let authority_display_name: String
    public let granted_scopes: LinkScopeData
    public let bootstrap_artifact: TrustBootstrapArtifactData
    public let paired_at: String
    public let last_seen_at: String?
    public let last_successful_session_at: String?
    public let reachability: String
    public let companion_access_token: String?

    public init(
        authority_node_id: String,
        authority_display_name: String,
        granted_scopes: LinkScopeData,
        bootstrap_artifact: TrustBootstrapArtifactData,
        paired_at: String,
        last_seen_at: String?,
        last_successful_session_at: String?,
        reachability: String,
        companion_access_token: String? = nil
    ) {
        self.authority_node_id = authority_node_id
        self.authority_display_name = authority_display_name
        self.granted_scopes = granted_scopes
        self.bootstrap_artifact = bootstrap_artifact
        self.paired_at = paired_at
        self.last_seen_at = last_seen_at
        self.last_successful_session_at = last_successful_session_at
        self.reachability = reachability
        self.companion_access_token = companion_access_token
    }
}

public protocol VelCompanionSecureStorage {
    func data(forKey key: String) throws -> Data?
    func setData(_ data: Data, forKey key: String) throws
    func removeData(forKey key: String) throws
}

public enum VelCompanionTrustStoreError: Error, LocalizedError {
    case keychain(OSStatus)
    case invalidIdentitySeed

    public var errorDescription: String? {
        switch self {
        case .keychain(let status):
            return "Keychain operation failed with status \(status)."
        case .invalidIdentitySeed:
            return "Could not create a valid companion identity."
        }
    }
}

public final class KeychainCompanionSecureStorage: VelCompanionSecureStorage {
    private let service: String

    public init(service: String = "vel.companion.trust") {
        self.service = service
    }

    public func data(forKey key: String) throws -> Data? {
        var query = baseQuery(forKey: key)
        query[kSecReturnData as String] = true
        query[kSecMatchLimit as String] = kSecMatchLimitOne
        var result: CFTypeRef?
        let status = SecItemCopyMatching(query as CFDictionary, &result)
        if status == errSecItemNotFound {
            return nil
        }
        guard status == errSecSuccess else {
            throw VelCompanionTrustStoreError.keychain(status)
        }
        return result as? Data
    }

    public func setData(_ data: Data, forKey key: String) throws {
        let query = baseQuery(forKey: key)
        let attributes = [kSecValueData as String: data]
        let updateStatus = SecItemUpdate(query as CFDictionary, attributes as CFDictionary)
        if updateStatus == errSecSuccess {
            return
        }
        if updateStatus != errSecItemNotFound {
            throw VelCompanionTrustStoreError.keychain(updateStatus)
        }

        var insert = query
        insert[kSecValueData as String] = data
        insert[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
        let insertStatus = SecItemAdd(insert as CFDictionary, nil)
        guard insertStatus == errSecSuccess else {
            throw VelCompanionTrustStoreError.keychain(insertStatus)
        }
    }

    public func removeData(forKey key: String) throws {
        let status = SecItemDelete(baseQuery(forKey: key) as CFDictionary)
        if status != errSecSuccess && status != errSecItemNotFound {
            throw VelCompanionTrustStoreError.keychain(status)
        }
    }

    private func baseQuery(forKey key: String) -> [String: Any] {
        [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: key,
        ]
    }
}

public final class InMemoryCompanionSecureStorage: VelCompanionSecureStorage {
    private var values: [String: Data] = [:]

    public init() {}

    public func data(forKey key: String) throws -> Data? {
        values[key]
    }

    public func setData(_ data: Data, forKey key: String) throws {
        values[key] = data
    }

    public func removeData(forKey key: String) throws {
        values.removeValue(forKey: key)
    }
}

public final class VelCompanionTrustStore {
    private enum Keys {
        static let phoneIdentity = "vel.companion.identity.v1"
        static let trustedAuthority = "vel.companion.trusted_authority.v1"
    }

    private let storage: VelCompanionSecureStorage
    private let encoder = JSONEncoder()
    private let decoder = JSONDecoder()

    public init(storage: VelCompanionSecureStorage = KeychainCompanionSecureStorage()) {
        self.storage = storage
    }

    public func loadOrCreatePhoneIdentity(
        deviceClass: String = "iphone",
        displayName: String = "iPhone companion"
    ) throws -> PhoneCompanionIdentityData {
        if let data = try storage.data(forKey: Keys.phoneIdentity) {
            return try decoder.decode(PhoneCompanionIdentityData.self, from: data)
        }
        let normalizedClass = normalizeIdentityPart(deviceClass)
        guard normalizedClass.isEmpty == false else {
            throw VelCompanionTrustStoreError.invalidIdentitySeed
        }
        let suffix = UUID().uuidString
            .replacingOccurrences(of: "-", with: "")
            .lowercased()
            .prefix(8)
        let identity = PhoneCompanionIdentityData(
            node_id: "phone_\(normalizedClass)_\(suffix)",
            node_display_name: displayName.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? "iPhone companion" : displayName,
            companion_kind: companionKind(forDeviceClass: normalizedClass)
        )
        try storage.setData(try encoder.encode(identity), forKey: Keys.phoneIdentity)
        return identity
    }

    public func trustedAuthority() throws -> TrustedAuthorityStateData? {
        guard let data = try storage.data(forKey: Keys.trustedAuthority) else {
            return nil
        }
        return try decoder.decode(TrustedAuthorityStateData.self, from: data)
    }

    public func saveTrustedAuthority(
        from artifact: TrustBootstrapArtifactData,
        companionAccessToken: String? = nil,
        pairedAt: Date = Date(),
        reachability: String = "unknown"
    ) throws -> TrustedAuthorityStateData {
        let timestamp = Self.iso8601Formatter.string(from: pairedAt)
        let state = TrustedAuthorityStateData(
            authority_node_id: artifact.trusted_node_id,
            authority_display_name: artifact.trusted_node_display_name,
            granted_scopes: artifact.scopes,
            bootstrap_artifact: artifact,
            paired_at: timestamp,
            last_seen_at: timestamp,
            last_successful_session_at: nil,
            reachability: reachability,
            companion_access_token: companionAccessToken
        )
        try storage.setData(try encoder.encode(state), forKey: Keys.trustedAuthority)
        return state
    }

    public func forgetTrustedAuthority() throws {
        try storage.removeData(forKey: Keys.trustedAuthority)
    }

    private func normalizeIdentityPart(_ value: String) -> String {
        value
            .lowercased()
            .map { character in
                character.isLetter || character.isNumber ? character : "_"
            }
            .reduce(into: "") { partial, character in
                if character != "_" || partial.last != "_" {
                    partial.append(character)
                }
            }
            .trimmingCharacters(in: CharacterSet(charactersIn: "_"))
    }

    private func companionKind(forDeviceClass deviceClass: String) -> LinkedNodeClassData {
        if deviceClass.contains("ipad") || deviceClass.contains("tablet") {
            return .tablet
        }
        if deviceClass.contains("watch") {
            return .watch
        }
        return .phone
    }

    private static let iso8601Formatter: ISO8601DateFormatter = {
        let formatter = ISO8601DateFormatter()
        formatter.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        return formatter
    }()
}
