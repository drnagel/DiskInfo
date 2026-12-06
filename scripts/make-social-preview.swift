// Draws the repository's social preview image (the picture shown when a link to the
// repository is shared), 1280 × 640 px as GitHub recommends.
//
// Usage: swift scripts/make-social-preview.swift <icon.png> <screenshot.png> <output.png>
//   e.g. swift scripts/make-social-preview.swift docs/images/icon.png \
//          docs/screenshots/light-smart.png docs/images/social-preview.png
//
// GitHub does not offer an API for this image: upload the result by hand in the
// repository's Settings > General > Social preview.

import AppKit

let args = CommandLine.arguments
guard args.count == 4,
      let icon = NSImage(contentsOfFile: args[1]),
      let screenshot = NSImage(contentsOfFile: args[2]) else {
    FileHandle.standardError.write("usage: make-social-preview.swift <icon.png> <screenshot.png> <output.png>\n".data(using: .utf8)!)
    exit(64)
}

let width = 1280, height = 640
let rep = NSBitmapImageRep(
    bitmapDataPlanes: nil, pixelsWide: width, pixelsHigh: height, bitsPerSample: 8,
    samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
    bytesPerRow: 0, bitsPerPixel: 0
)!
NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
let ctx = NSGraphicsContext.current!.cgContext

func color(_ hex: UInt32, _ alpha: CGFloat = 1) -> NSColor {
    NSColor(
        srgbRed: CGFloat((hex >> 16) & 0xFF) / 255,
        green: CGFloat((hex >> 8) & 0xFF) / 255,
        blue: CGFloat(hex & 0xFF) / 255,
        alpha: alpha
    )
}

// Background: deep blue, in the family of the icon, with a soft glow behind the window.
let canvas = NSRect(x: 0, y: 0, width: width, height: height)
NSGradient(colors: [color(0x0A1A38), color(0x0F3270)])!.draw(in: canvas, angle: 20)
ctx.saveGState()
let glow = CGGradient(
    colorsSpace: CGColorSpace(name: CGColorSpace.sRGB),
    colors: [color(0x3D9BFF, 0.35).cgColor, color(0x3D9BFF, 0).cgColor] as CFArray,
    locations: [0, 1]
)!
ctx.drawRadialGradient(
    glow, startCenter: CGPoint(x: 990, y: 300), startRadius: 0,
    endCenter: CGPoint(x: 990, y: 300), endRadius: 460, options: []
)
ctx.restoreGState()

// Right: the app window, slightly larger than half its size, running off the bottom edge.
let shotWidth: CGFloat = 500
let shotHeight = shotWidth * screenshot.size.height / screenshot.size.width
let shotRect = NSRect(x: 730, y: 640 - 70 - shotHeight, width: shotWidth, height: shotHeight)
let windowShape = NSBezierPath(roundedRect: shotRect, xRadius: 12, yRadius: 12)
ctx.saveGState()
ctx.setShadow(offset: CGSize(width: 0, height: -18), blur: 50, color: color(0x000000, 0.55).cgColor)
color(0xE4E6EA).setFill()
windowShape.fill()
ctx.restoreGState()
ctx.saveGState()
windowShape.addClip()
screenshot.draw(in: shotRect)
ctx.restoreGState()
color(0xFFFFFF, 0.18).setStroke()
windowShape.lineWidth = 1
windowShape.stroke()

// Left: icon, name, tagline and a row of facts.
icon.draw(in: NSRect(x: 80, y: 392, width: 168, height: 168))

func text(_ string: String, _ font: NSFont, _ textColor: NSColor, at point: NSPoint, kern: CGFloat = 0) {
    NSAttributedString(string: string, attributes: [
        .font: font, .foregroundColor: textColor, .kern: kern,
    ]).draw(at: point)
}

text("DiskInfo", .systemFont(ofSize: 92, weight: .bold), .white, at: NSPoint(x: 76, y: 262), kern: -1.5)
text("Disk health for your Mac,", .systemFont(ofSize: 36, weight: .medium), color(0xD6E6FF), at: NSPoint(x: 80, y: 214))
text("at a glance.", .systemFont(ofSize: 36, weight: .medium), color(0xD6E6FF), at: NSPoint(x: 80, y: 170))

// Fact pills.
var x: CGFloat = 80
for label in ["S.M.A.R.T. / NVMe", "Temperature", "Free & open source"] {
    let font = NSFont.systemFont(ofSize: 21, weight: .semibold)
    let size = (label as NSString).size(withAttributes: [.font: font])
    let pill = NSRect(x: x, y: 96, width: size.width + 32, height: 42)
    let shape = NSBezierPath(roundedRect: pill, xRadius: 21, yRadius: 21)
    color(0xFFFFFF, 0.10).setFill()
    shape.fill()
    color(0xFFFFFF, 0.22).setStroke()
    shape.lineWidth = 1
    shape.stroke()
    text(label, font, .white, at: NSPoint(x: x + 16, y: 96 + (42 - size.height) / 2))
    x += pill.width + 12
}

// A small green "Good" dot, echoing the app's status colors.
let dot = NSRect(x: 80, y: 52, width: 14, height: 14)
color(0x2FB866).setFill()
NSBezierPath(ovalIn: dot).fill()
text("macOS 13 or later · Apple Silicon and Intel", .systemFont(ofSize: 20, weight: .regular),
     color(0xA9C2E8), at: NSPoint(x: 104, y: 46))

NSGraphicsContext.restoreGraphicsState()
let png = rep.representation(using: .png, properties: [:])!
try! png.write(to: URL(fileURLWithPath: args[3]))
print("wrote \(args[3]) (\(width)×\(height))")
