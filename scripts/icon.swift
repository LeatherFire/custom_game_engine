// Luma's macOS icon. Draw in a 1024pt coordinate system at every icon size.
import CoreGraphics
import Foundation
import ImageIO

let space = CGColorSpace(name: CGColorSpace.sRGB)!
func color(_ rgb: Int, _ alpha: CGFloat = 1) -> CGColor {
    CGColor(colorSpace: space, components: [CGFloat(rgb >> 16) / 255,
        CGFloat((rgb >> 8) & 255) / 255, CGFloat(rgb & 255) / 255, alpha])!
}

func draw(_ size: Int) -> CGImage {
    let c = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8,
        bytesPerRow: 0, space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    let scale = CGFloat(size) / 1024
    c.translateBy(x: 0, y: CGFloat(size))
    c.scaleBy(x: scale, y: -scale)
    let edges: CGGradientDrawingOptions = [.drawsBeforeStartLocation, .drawsAfterEndLocation]
    func point(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: x, y: y) }
    func fill(_ shape: CGPath, _ a: CGPoint, _ b: CGPoint, _ colors: [Int], rim: CGFloat = 0.28) {
        c.saveGState()
        c.addPath(shape)
        c.clip()
        let gradient = CGGradient(colorsSpace: space, colors: colors.map { color($0) } as CFArray, locations: nil)!
        c.drawLinearGradient(gradient, start: a, end: b, options: edges)
        c.addPath(shape)
        c.setStrokeColor(color(0xffffff, rim))
        c.setLineWidth(6)
        c.strokePath()
        c.restoreGState()
    }
    func glow(_ center: CGPoint, _ radius: CGFloat, _ rgb: Int, _ opacity: CGFloat, height: CGFloat = 1) {
        c.saveGState()
        c.translateBy(x: center.x, y: center.y)
        c.scaleBy(x: 1, y: height)
        let colors = [color(rgb, opacity), color(rgb, opacity * 0.4), color(rgb, 0)]
        let gradient = CGGradient(colorsSpace: space, colors: colors as CFArray, locations: nil)!
        c.drawRadialGradient(gradient, startCenter: .zero, startRadius: 0, endCenter: .zero,
                             endRadius: radius, options: [])
        c.restoreGState()
    }
    func face(_ corners: CGPoint...) -> CGPath {
        let path = CGMutablePath()
        path.addLines(between: corners)
        path.closeSubpath()
        return path
    }
    let tile = CGPath(roundedRect: CGRect(x: 100, y: 100, width: 824, height: 824),
                      cornerWidth: 187, cornerHeight: 187, transform: nil)
    c.saveGState()
    c.setShadow(offset: CGSize(width: 0, height: -13 * scale), blur: 22 * scale, color: color(0, 0.38))
    c.addPath(tile)
    c.fillPath()
    c.restoreGState()
    fill(tile, point(220, 100), point(700, 924), [0x353c66, 0x1b2446, 0x11172c, 0x06091a], rim: 0.15)
    c.addPath(tile)
    c.clip()
    glow(point(382, 680), 395, 0x1765ff, 0.52, height: 0.62)
    glow(point(510, 765), 325, 0x000213, 0.87, height: 0.27)

    // A folded sheet of blue glass, with light spilling onto both planes.
    let a = point(231, 584), b = point(508, 424), d = point(793, 584), e = point(512, 744)
    let top = point(508, 205), tip = point(231, 363)
    let left = point(231, 644), bottom = point(512, 804), right = point(793, 644)
    fill(face(tip, top, b, a), a, top, [0x386bfc, 0x6fabff, 0xb6f6ff, 0x70a6ff])
    fill(face(a, e, bottom, left), a, bottom, [0x3365db, 0x63dfff, 0x4683ff])
    fill(face(e, d, right, bottom), bottom, d, [0x142776, 0x3367ce, 0x253b8f])
    fill(face(a, b, d, e), a, d, [0x378cf6, 0xb9dbff, 0x87a8ff, 0x775dee], rim: 0.68)
    glow(point(567, 460), 338, 0xff7043, 0.72)
    glow(point(560, 608), 180, 0xffebba, 0.83, height: 0.41)
    glow(point(558, 598), 139, 0x98366b, 0.84, height: 0.13)
    let orb = CGPath(ellipseIn: CGRect(x: 397, y: 272, width: 326, height: 326), transform: nil)
    fill(orb, point(493, 299), point(611, 586), [0xfffefe, 0xfff6c7, 0xffb658, 0xff6439, 0xd63965])
    glow(point(448, 347), 152, 0xfffab5, 0.49)
    return c.makeImage()!
}

let folder = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
for size in [16, 32, 128, 256, 512] {
    for factor in [1, 2] {
        let suffix = factor == 2 ? "@2x" : ""
        let file = folder.appendingPathComponent("icon_\(size)x\(size)\(suffix).png")
        let png = CGImageDestinationCreateWithURL(file as CFURL, "public.png" as CFString, 1, nil)!
        CGImageDestinationAddImage(png, draw(size * factor), nil)
        precondition(CGImageDestinationFinalize(png), "Could not write \(file.path)")
    }
}
