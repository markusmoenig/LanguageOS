// SPDX-License-Identifier: MPL-2.0
import Foundation

/// Velocities are in UIKit points per second. Integrate exponential drag over
/// elapsed time so 60 Hz, ProMotion and dropped frames travel the same distance.
struct ScrollMomentum {
    private var velocity: CGFloat = 0
    private var sampleTime: TimeInterval = 0
    private var lastFrame: TimeInterval?
    private let stopSpeed: CGFloat = 12
    var active: Bool { lastFrame != nil }

    mutating func begin(at time: TimeInterval) {
        velocity = 0
        lastFrame = nil
        sampleTime = time
    }

    mutating func moved(by delta: CGFloat, at time: TimeInterval) {
        let dt = time - sampleTime
        guard dt > 0 else { return }
        sampleTime = time
        let speed = delta / dt
        if dt > 0.08 || speed * velocity < 0 { velocity = 0 }
        let weight = 1 - exp(-dt / 0.032)
        velocity += (speed - velocity) * weight
    }

    mutating func release(at time: TimeInterval, speed: CGFloat? = nil) {
        if let speed { velocity = speed }
        else if time - sampleTime > 0.075 { velocity = 0 }
        guard abs(velocity) >= 85 else { stop(); return }
        velocity = min(4000, max(-4000, velocity))
        lastFrame = time
    }

    mutating func stop() {
        velocity = 0
        lastFrame = nil
    }

    mutating func advance(to time: TimeInterval) -> CGFloat {
        guard let previous = lastFrame, time > previous else { return 0 }
        let dt = time - previous
        guard dt < 0.2 else { stop(); return 0 }
        let drag = 3.2
        let next = velocity * exp(-drag * dt)
        let delta = (velocity - next) / drag
        velocity = next
        lastFrame = time
        if abs(next) < stopSpeed { stop() }
        return delta
    }
}
