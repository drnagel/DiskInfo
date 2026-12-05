// Draws the DiskInfoMac app icon and writes an .iconset folder.
// Usage: swift scripts/make-icon.swift <output.iconset> [preview.png]
// Then:  iconutil -c icns <output.iconset>
//
// Design: a silver disk platter (reads as "disk" at any size) inside a green
// health gauge ring, on a blue rounded square. Generated from code so the
// repository holds no binary artwork.

import AppKit

private func color(_ hex: UInt32, _ alpha: CGFloat = 1) -> CGColor {
    CGColor(
        srgbRed: CGFloat((hex >> 16) & 0xFF) / 255,
        green: CGFloat((hex >> 8) & 0xFF) / 255,
        blue: CGFloat(hex & 0xFF) / 255,
        alpha: alpha
    )
}

private func gradient(_ colors: [CGColor], _ locations: [CGFloat]? = nil) -> CGGradient {
    CGGradient(colorsSpace: CGColorSpace(name: CGColorSpace.sRGB), colors: colors as CFArray, locations: locations)!
}

func drawIcon(in ctx: CGContext, size: CGFloat) {
    let s = size / 1024
    ctx.scaleBy(x: s, y: s)

    // Rounded square on Apple's 1024 grid (824 pt body, 100 pt margin).
    let body = CGRect(x: 100, y: 100, width: 824, height: 824)
    let squircle = CGPath(roundedRect: body, cornerWidth: 185, cornerHeight: 185, transform: nil)

    ctx.saveGState()
    ctx.setShadow(offset: CGSize(width: 0, height: -10), blur: 24, color: color(0x000000, 0.35))
    ctx.addPath(squircle)
    ctx.setFillColor(color(0x1565C0))
    ctx.fillPath()
    ctx.restoreGState()

    ctx.saveGState()
    ctx.addPath(squircle)
    ctx.clip()
    ctx.drawLinearGradient(
        gradient([color(0x3D9BFF), color(0x0B4AA8)]),
        start: CGPoint(x: 512, y: 924), end: CGPoint(x: 512, y: 100), options: []
    )
    ctx.restoreGState()

    let center = CGPoint(x: 512, y: 512)

    // Health gauge: faint track plus a green arc covering three quarters, clockwise from the top.
    let ringRadius: CGFloat = 318
    ctx.setLineWidth(52)
    ctx.setLineCap(.round)
    ctx.setStrokeColor(color(0xFFFFFF, 0.20))
    ctx.addArc(center: center, radius: ringRadius, startAngle: 0, endAngle: .pi * 2, clockwise: false)
    ctx.strokePath()

    ctx.saveGState()
    let arc = CGMutablePath()
    arc.addArc(center: center, radius: ringRadius, startAngle: .pi / 2, endAngle: -.pi, clockwise: true)
    let stroked = arc.copy(strokingWithWidth: 52, lineCap: .round, lineJoin: .round, miterLimit: 10)
    ctx.addPath(stroked)
    ctx.clip()
    ctx.drawLinearGradient(
        gradient([color(0x5BE584), color(0x1FB854)]),
        start: CGPoint(x: 512, y: 850), end: CGPoint(x: 512, y: 180), options: []
    )
    ctx.restoreGState()

    // Platter.
    let platterRadius: CGFloat = 250
    let platterRect = CGRect(x: center.x - platterRadius, y: center.y - platterRadius,
                             width: platterRadius * 2, height: platterRadius * 2)
    ctx.saveGState()
    ctx.setShadow(offset: CGSize(width: 0, height: -8), blur: 18, color: color(0x001A40, 0.45))
    ctx.setFillColor(color(0xC9D0DA))
    ctx.fillEllipse(in: platterRect)
    ctx.restoreGState()

    ctx.saveGState()
    ctx.addEllipse(in: platterRect)
    ctx.clip()
    ctx.drawRadialGradient(
        gradient([color(0xFFFFFF), color(0xE3E8EF), color(0xAEB7C4)], [0, 0.55, 1]),
        startCenter: CGPoint(x: 470, y: 580), startRadius: 0,
        endCenter: center, endRadius: platterRadius, options: []
    )
    // Recording tracks.
    ctx.setLineWidth(3)
    ctx.setStrokeColor(color(0x5A6678, 0.12))
    for r in stride(from: CGFloat(120), through: 230, by: 36) {
        ctx.strokeEllipse(in: CGRect(x: center.x - r, y: center.y - r, width: r * 2, height: r * 2))
    }
    ctx.restoreGState()

    ctx.setLineWidth(4)
    ctx.setStrokeColor(color(0x6B7686, 0.6))
    ctx.strokeEllipse(in: platterRect.insetBy(dx: 2, dy: 2))

    // Spindle hub.
    let hub: [(CGFloat, CGColor)] = [(74, color(0x8D97A6)), (52, color(0xD5DBE3)), (20, color(0x3A4452))]
    for (r, c) in hub {
        ctx.setFillColor(c)
        ctx.fillEllipse(in: CGRect(x: center.x - r, y: center.y - r, width: r * 2, height: r * 2))
    }

    // Read/write arm: the detail that makes it a hard drive rather than a CD.
    let pivot = CGPoint(x: 712, y: 318)
    let head = CGPoint(x: 590, y: 650)
    let dx = head.x - pivot.x, dy = head.y - pivot.y
    let length = (dx * dx + dy * dy).squareRoot()
    let nx = -dy / length, ny = dx / length // unit normal
    let arm = CGMutablePath()
    arm.move(to: CGPoint(x: pivot.x + nx * 26, y: pivot.y + ny * 26))
    arm.addLine(to: CGPoint(x: head.x + nx * 13, y: head.y + ny * 13))
    arm.addLine(to: CGPoint(x: head.x - nx * 13, y: head.y - ny * 13))
    arm.addLine(to: CGPoint(x: pivot.x - nx * 26, y: pivot.y - ny * 26))
    arm.closeSubpath()
    ctx.saveGState()
    ctx.setShadow(offset: CGSize(width: 4, height: -8), blur: 12, color: color(0x001A40, 0.45))
    ctx.addPath(arm)
    ctx.setFillColor(color(0x404B5B))
    ctx.fillPath()
    // Head slider.
    ctx.translateBy(x: head.x, y: head.y)
    ctx.rotate(by: atan2(dy, dx))
    ctx.addPath(CGPath(roundedRect: CGRect(x: -6, y: -20, width: 34, height: 40), cornerWidth: 8, cornerHeight: 8, transform: nil))
    ctx.setFillColor(color(0x2E3744))
    ctx.fillPath()
    ctx.restoreGState()

    ctx.saveGState()
    ctx.setShadow(offset: CGSize(width: 0, height: -6), blur: 10, color: color(0x001A40, 0.45))
    ctx.setFillColor(color(0x8A95A5))
    ctx.fillEllipse(in: CGRect(x: pivot.x - 46, y: pivot.y - 46, width: 92, height: 92))
    ctx.restoreGState()
    ctx.setFillColor(color(0xD5DBE3))
    ctx.fillEllipse(in: CGRect(x: pivot.x - 28, y: pivot.y - 28, width: 56, height: 56))
    ctx.setFillColor(color(0x3A4452))
    ctx.fillEllipse(in: CGRect(x: pivot.x - 11, y: pivot.y - 11, width: 22, height: 22))
}

func pngData(pixels: Int) throws -> Data {
    guard let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: pixels, pixelsHigh: pixels,
                                     bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
                                     colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0),
          let context = NSGraphicsContext(bitmapImageRep: rep) else {
        throw NSError(domain: "icon", code: 1)
    }
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = context
    drawIcon(in: context.cgContext, size: CGFloat(pixels))
    NSGraphicsContext.restoreGraphicsState()
    guard let data = rep.representation(using: .png, properties: [:]) else {
        throw NSError(domain: "icon", code: 2)
    }
    return data
}

let args = CommandLine.arguments
guard args.count >= 2 else {
    FileHandle.standardError.write("usage: make-icon.swift <output.iconset> [preview.png]\n".data(using: .utf8)!)
    exit(64)
}
let out = URL(fileURLWithPath: args[1])
try FileManager.default.createDirectory(at: out, withIntermediateDirectories: true)
for base in [16, 32, 128, 256, 512] {
    try pngData(pixels: base).write(to: out.appendingPathComponent("icon_\(base)x\(base).png"))
    try pngData(pixels: base * 2).write(to: out.appendingPathComponent("icon_\(base)x\(base)@2x.png"))
}
if args.count >= 3 {
    try pngData(pixels: 1024).write(to: URL(fileURLWithPath: args[2]))
}
