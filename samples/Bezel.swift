import SwiftUI

/// A two-tone rotating bezel, 24-hour scale.
@MainActor
@Observable
final class Bezel {
    enum Half: String, CaseIterable { case day, night }

    private(set) var rotation: Double = 0
    let hours = 24

    func half(at hour: Int) -> Half {
        hour < hours / 2 ? .day : .night
    }

    @discardableResult
    func turn(by clicks: Int) -> Double {
        rotation = (rotation + Double(clicks) * 7.5).truncatingRemainder(dividingBy: 360)
        return rotation
    }
}

struct BezelView: View {
    @State private var bezel = Bezel()
    let label = "GMT \(24)h"

    var body: some View {
        Text(label)
            .foregroundStyle(Color(red: 0.91, green: 0.76, blue: 0.58))
            .onTapGesture { bezel.turn(by: 1) }
    }
}
