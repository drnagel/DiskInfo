// Draws the DiskInfoMac app icon and writes an .iconset folder.
// Usage: swift scripts/make-icon.swift <output.iconset>
// Then:  iconutil -c icns <output.iconset>
//
// The icon is generated from code so the repository holds no binary artwork.

import AppKit

func drawIcon(size: CGFloat) -> NSImage {
    let image = NSImage(size: NSSize(width: size, height: size))
    image.lockFocus()
    let s = size / 1024

    // Background: rounded square, slate.
    let bgRect = NSRect(x: 100 * s, y: 100 * s, width: 824 * s, height: 824 * s)
    NSColor(calibratedRed: 0.13, green: 0.17, blue: 0.24, alpha: 1).setFill()
    NSBezierPath(roundedRect: bgRect, xRadius: 185 * s, yRadius: 185 * s).fill()

    // Drive body.
    let body = NSRect(x: 230 * s, y: 330 * s, width: 564 * s, height: 360 * s)
    NSColor(calibratedWhite: 0.90, alpha: 1).setFill()
    NSBezierPath(roundedRect: body, xRadius: 56 * s, yRadius: 56 * s).fill()

    // Label strip.
    NSColor(calibratedWhite: 0.78, alpha: 1).setFill()
    NSBezierPath(roundedRect: NSRect(x: 290 * s, y: 560 * s, width: 444 * s, height: 70 * s),
                 xRadius: 16 * s, yRadius: 16 * s).fill()

    // Health pulse line across the drive.
    let green = NSColor(calibratedRed: 0.18, green: 0.70, blue: 0.40, alpha: 1)
    let pulse = NSBezierPath()
    pulse.lineWidth = 34 * s
    pulse.lineCapStyle = .round
    pulse.lineJoinStyle = .round
    pulse.move(to: NSPoint(x: 290 * s, y: 440 * s))
    pulse.line(to: NSPoint(x: 420 * s, y: 440 * s))
    pulse.line(to: NSPoint(x: 470 * s, y: 520 * s))
    pulse.line(to: NSPoint(x: 540 * s, y: 380 * s))
    pulse.line(to: NSPoint(x: 590 * s, y: 440 * s))
    pulse.line(to: NSPoint(x: 640 * s, y: 440 * s))
    green.setStroke()
    pulse.stroke()

    // Status LED.
    green.setFill()
    NSBezierPath(ovalIn: NSRect(x: 680 * s, y: 410 * s, width: 60 * s, height: 60 * s)).fill()

    image.unlockFocus()
    return image
}

func writePNG(_ image: NSImage, pixels: Int, to url: URL) throws {
    guard let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: pixels, pixelsHigh: pixels,
                                     bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
                                     colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0) else {
        throw NSError(domain: "icon", code: 1)
    }
    rep.size = NSSize(width: pixels, height: pixels)
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
    image.draw(in: NSRect(x: 0, y: 0, width: pixels, height: pixels))
    NSGraphicsContext.restoreGraphicsState()
    guard let data = rep.representation(using: .png, properties: [:]) else {
        throw NSError(domain: "icon", code: 2)
    }
    try data.write(to: url)
}

let args = CommandLine.arguments
guard args.count == 2 else {
    FileHandle.standardError.write("usage: make-icon.swift <output.iconset>\n".data(using: .utf8)!)
    exit(64)
}
let out = URL(fileURLWithPath: args[1])
try FileManager.default.createDirectory(at: out, withIntermediateDirectories: true)

let master = drawIcon(size: 1024)
for base in [16, 32, 128, 256, 512] {
    try writePNG(master, pixels: base, to: out.appendingPathComponent("icon_\(base)x\(base).png"))
    try writePNG(master, pixels: base * 2, to: out.appendingPathComponent("icon_\(base)x\(base)@2x.png"))
}
