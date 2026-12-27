// SPDX-License-Identifier: MPL-2.0
// swiftc apple/ScrollMomentum.swift apple/tests/main.swift -o target/scroll-tests
import Foundation
func travel(fps: Double) -> CGFloat {
    var scroll = ScrollMomentum()
    scroll.release(at: 1, speed: 1200)
    var distance: CGFloat = 0
    var frame = 0
    while scroll.active {
        frame += 1
        distance += scroll.advance(to: 1 + Double(frame)/fps)
        precondition(frame < 3 * Int(fps))
    }
    return distance
}
let sixty = travel(fps:60)
precondition(abs(sixty-travel(fps:120)) < 1 && (360...380).contains(sixty))
var pan = ScrollMomentum()
pan.begin(at: 0)
pan.moved(by: 2,at: 0.06)
pan.release(at: 0.07)
precondition(!pan.active)
pan.begin(at: 1)
pan.moved(by: 24, at: 1.016)
pan.moved(by: -21, at: 1.032)
pan.release(at: 1.035)
precondition(pan.advance(to: 1.051)<0)
pan.begin(at: 2)
precondition(!pan.active)
pan.moved(by: 32,at: 2.016)
pan.release(at: 2.2)
precondition(!pan.active)
pan.release(at: 3,speed: 1000)
precondition(pan.advance(to: 3.5)==0 && !pan.active)
print("Momentum checks passed. 60 Hz travel",sixty,"120 Hz travel",travel(fps:120))
