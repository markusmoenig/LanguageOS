// SPDX-License-Identifier: MPL-2.0
import AppKit
let original = try String(contentsOfFile: "docs/book.svg", encoding: .utf8)
let svg = original.replacingOccurrences(of: "viewBox=\"0 0 40 40\"", with: "width=\"1024\" height=\"1024\" viewBox=\"-10 -10 60 60\"")
    .replacingOccurrences(of: "<path d=", with: "<rect x=\"-6\" y=\"-6\" width=\"52\" height=\"52\" rx=\"12\" fill=\"#faf7ef\" stroke=\"none\"/><path d=")
let image = NSImage(data: Data(svg.utf8))!
for size in [16,32,128,256,512] {
    for scale in [1,2] {
        let px = size * scale
        let bitmap = NSBitmapImageRep(bitmapDataPlanes:nil, pixelsWide:px, pixelsHigh:px, bitsPerSample:8,
            samplesPerPixel:4, hasAlpha:true, isPlanar:false, colorSpaceName:.deviceRGB, bytesPerRow:0, bitsPerPixel:0)!
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: bitmap)
        image.draw(in: NSRect(x:0,y:0,width:px,height:px))
        NSGraphicsContext.restoreGraphicsState()
        let suffix = scale == 1 ? "" : "@2x"
        try bitmap.representation(using:.png,properties:[:])!.write(to: URL(fileURLWithPath:"target/LanguageOS.iconset/icon_\(size)x\(size)\(suffix).png"))
    }
}
