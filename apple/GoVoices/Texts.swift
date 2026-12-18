import App
import Observation

/// The editor's words that don't change, as the core sent them once at
/// start (`ShowTexts`): what each setting does and what each block of the
/// Layers diagram is, for their tooltips. Renders don't carry them.
@MainActor
@Observable
final class Texts {
    static let shared = Texts()

    /// What each setting does to the sound.
    private(set) var settings: [Setting: String] = [:]
    /// What each block is, by its section.
    private(set) var blocks: [Section: String] = [:]

    func take(_ texts: ShowTexts) {
        settings = Dictionary(texts.settings.map { ($0.setting, $0.help) }, uniquingKeysWith: { first, _ in first })
        blocks = Dictionary(texts.blocks.map { ($0.section, $0.what) }, uniquingKeysWith: { first, _ in first })
    }
}
