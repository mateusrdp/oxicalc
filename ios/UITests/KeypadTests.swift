import XCTest

/// Uses the calculator the way a person does, through its keypad.
final class KeypadTests: XCTestCase {
    private let app = XCUIApplication()

    override func setUp() {
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
        app.launch()
    }

    private func tap(_ keys: String...) {
        for key in keys {
            app.buttons[key].firstMatch.tap()
        }
    }

    private func screenshot(_ name: String) {
        let attachment = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        attachment.name = name
        attachment.lifetime = .keepAlways
        add(attachment)
    }

    func testCalculation() {
        XCTAssert(app.buttons["7"].firstMatch.waitForExistence(timeout: 30), app.debugDescription)
        tap("7", "×", "6", "ENTER")
        XCTAssert(app.buttons["7*6 = 42"].firstMatch.waitForExistence(timeout: 5), app.debugDescription)
        XCTAssertFalse(app.keyboards.firstMatch.exists, "the system's keyboard covers the keypad")
        screenshot("portrait")

        XCUIDevice.shared.orientation = .landscapeLeft
        tap("+", "1", "ENTER")
        XCTAssert(app.buttons["ans+1 = 43"].firstMatch.waitForExistence(timeout: 5))
        screenshot("landscape")
    }

    /// Not a pass or fail test: the time is for the journal and the log.
    func testStartTime() {
        measure(metrics: [XCTApplicationLaunchMetric()]) { app.launch() }
    }
}
