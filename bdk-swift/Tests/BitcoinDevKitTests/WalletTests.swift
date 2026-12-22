import XCTest
@testable import BitcoinDevKit

final class WalletTests: XCTestCase {
    private let descriptor = try! Descriptor(
        descriptor: "wpkh(tprv8ZgxMBicQKsPf2qfrEygW6fdYseJDDrVnDv26PH5BHdvSuG6ecCbHqLVof9yZcMoM31z9ur3tTYbSnr1WBqbGX97CbXcmp5H6qeMpyvx35B/84h/1h/1h/0/*)",
        networkKind: NetworkKind.test
    )
    private let changeDescriptor = try! Descriptor(
        descriptor: "wpkh(tprv8ZgxMBicQKsPf2qfrEygW6fdYseJDDrVnDv26PH5BHdvSuG6ecCbHqLVof9yZcMoM31z9ur3tTYbSnr1WBqbGX97CbXcmp5H6qeMpyvx35B/84h/1h/1h/1/*)",
        networkKind: NetworkKind.test
    )

    func testNewAddress() throws {
        let persister = try Persister.newInMemory()
        let wallet = try Wallet(
            descriptor: descriptor,
            changeDescriptor: changeDescriptor,
            network: .signet,
            persister: persister
        )
        let addressInfo: AddressInfo = try wallet.revealNextAddress(keychain: KeychainKind.external)

        XCTAssertTrue(addressInfo.address.isValidForNetwork(network: Network.testnet),
                     "Address is not valid for testnet network")
        XCTAssertTrue(addressInfo.address.isValidForNetwork(network: Network.signet),
                     "Address is not valid for signet network")
        XCTAssertFalse(addressInfo.address.isValidForNetwork(network: Network.regtest),
                      "Address is valid for regtest network, but it shouldn't be")
        XCTAssertFalse(addressInfo.address.isValidForNetwork(network: Network.bitcoin),
                      "Address is valid for bitcoin network, but it shouldn't be")

        XCTAssertEqual(addressInfo.address.description, "tb1qhjys9wxlfykmte7ftryptx975uqgd6kcm6a7z4")
    }

    func testTryFinalizePsbtReportsInputOutcomes() throws {
        let wallet = try Wallet(
            descriptor: descriptor,
            changeDescriptor: changeDescriptor,
            network: .signet,
            persister: Persister.newInMemory()
        )
        // Two unknown inputs: the second already has a final witness.
        let psbt = try Psbt(psbtBase64: "cHNidP8BAFwCAAAAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD/////AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAAAAAP////8AAAAAAAAAAQgDAQEBAA==")
        let outcome = try wallet.tryFinalizePsbt(psbt: psbt)

        XCTAssertFalse(outcome.isFinalized)
        XCTAssertEqual(outcome.outcomes.count, 2)
        XCTAssertFalse(try XCTUnwrap(outcome.outcomes[0]).isFinalized())
        XCTAssertTrue(try XCTUnwrap(outcome.outcomes[1]).isFinalized())
        guard case .missingDescriptor? = outcome.outcomes[0] else {
            return XCTFail("Expected a missing descriptor for input 0")
        }
        guard case .alreadyFinalized? = outcome.outcomes[1] else {
            return XCTFail("Expected input 1 to remain finalized")
        }
    }

    func testBalance() throws {
        let persister = try Persister.newInMemory()
        let wallet = try Wallet(
            descriptor: descriptor,
            changeDescriptor: changeDescriptor,
            network: .signet,
            persister: persister
        )

        XCTAssertEqual(wallet.balance().total.toSat(), 0)
    }
}
