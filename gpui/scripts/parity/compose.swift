// Puts two screenshots side by side, Dokedu left and Strata right, trimming empty rows at the bottom of
// each (the Strata capture comes from a tall window):
//   swift scripts/parity/compose.swift <out.png> <left.png> <right.png> [max-height-px]
// With a max height, the output is split into numbered parts: out-1.png, out-2.png, ...
//   swift scripts/parity/compose.swift --stack <out.png> <top.png> <bottom.png> <top-height-px> <bottom-skip-px>
// stacks two captures of one page (the top one cropped to its first rows, the bottom one without its first
// rows, which hold the window's rounded corners), for pages taller than a screenshot.
import CoreGraphics
import Foundation
import ImageIO
import UniformTypeIdentifiers

func load(_ path: String) -> CGImage {
    let src = CGImageSourceCreateWithURL(URL(fileURLWithPath: path) as CFURL, nil)!
    return CGImageSourceCreateImageAtIndex(src, 0, nil)!
}

func rgba(_ image: CGImage) -> (data: [UInt8], width: Int, height: Int) {
    let w = image.width, h = image.height
    var data = [UInt8](repeating: 0, count: w * h * 4)
    let ctx = CGContext(data: &data, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
                        space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    ctx.draw(image, in: CGRect(x: 0, y: 0, width: w, height: h))
    return (data, w, h)
}

/// The number of rows that hold content: trailing rows the same color as the last row are dropped.
func contentHeight(_ image: CGImage) -> Int {
    let (data, w, h) = rgba(image)
    // Memory rows run top to bottom
    func row(_ y: Int) -> ArraySlice<UInt8> { data[(y * w * 4)..<((y + 1) * w * 4)] }
    // Sample the background above the window's rounded bottom corners, and skip the side edges
    let edge = min(60, h / 4)
    let blank = Array(row(h - 1 - edge))
    var y = h - 1 - edge
    while y > 0 {
        let r = row(y)
        var same = true
        var i = r.startIndex + edge * 4
        while i < r.endIndex - edge * 4 {
            if abs(Int(r[i]) - Int(blank[i - r.startIndex])) > 3 { same = false; break }
            i += 4 * 7
        }
        if !same { break }
        y -= 1
    }
    return min(h, y + 40)
}

func write(_ image: CGImage, _ name: String) {
    let dest = CGImageDestinationCreateWithURL(URL(fileURLWithPath: name) as CFURL, UTType.png.identifier as CFString, 1, nil)!
    CGImageDestinationAddImage(dest, image, nil)
    CGImageDestinationFinalize(dest)
}

if CommandLine.arguments[1] == "--stack" {
    let a = CommandLine.arguments
    let top = load(a[3]), full = load(a[4]), cut = min(Int(a[5])!, top.height), skip = Int(a[6])!
    let bottom = full.cropping(to: CGRect(x: 0, y: skip, width: full.width, height: full.height - skip))!
    let height = cut + bottom.height
    let ctx = CGContext(data: nil, width: top.width, height: height, bitsPerComponent: 8, bytesPerRow: 0,
                        space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    ctx.draw(top.cropping(to: CGRect(x: 0, y: 0, width: top.width, height: cut))!,
             in: CGRect(x: 0, y: bottom.height, width: top.width, height: cut))
    ctx.draw(bottom, in: CGRect(x: 0, y: 0, width: bottom.width, height: bottom.height))
    write(ctx.makeImage()!, a[2])
    exit(0)
}

let args = CommandLine.arguments
let out = args[1], left = load(args[2]), right = load(args[3])
let maxHeight = args.count > 4 ? Int(args[4])! : Int.max
let lh = contentHeight(left), rh = contentHeight(right)
let gap = 24
let width = left.width + gap + right.width
let total = max(lh, rh)
let parts = max(1, Int((Double(total) / Double(min(maxHeight, total))).rounded(.up)))
let partHeight = Int((Double(total) / Double(parts)).rounded(.up))

for part in 0..<parts {
    let top = part * partHeight
    let height = min(partHeight, total - top)
    let ctx = CGContext(data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0,
                        space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    ctx.setFillColor(CGColor(red: 1, green: 0, blue: 1, alpha: 1))
    ctx.fill(CGRect(x: 0, y: 0, width: width, height: height))
    // CG's origin is bottom-left: an image's row `top` sits at y = height - (imageHeight - top)
    for (image, x, contentH) in [(left, 0, lh), (right, left.width + gap, rh)] {
        if top >= contentH { continue }
        let visible = min(height, contentH - top)
        let cropped = image.cropping(to: CGRect(x: 0, y: top, width: image.width, height: visible))!
        ctx.draw(cropped, in: CGRect(x: x, y: height - visible, width: image.width, height: visible))
    }
    let name = parts == 1 ? out : out.replacingOccurrences(of: ".png", with: "-\(part + 1).png")
    write(ctx.makeImage()!, name)
    print(name)
}
