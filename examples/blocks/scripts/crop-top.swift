// Removes the top rows of a PNG in place.
// Usage: swift crop-top.swift <file.png> <rows>
import CoreGraphics
import Foundation
import ImageIO
import UniformTypeIdentifiers

let url = URL(fileURLWithPath: CommandLine.arguments[1])
let rows = Int(CommandLine.arguments[2]) ?? 0
guard let source = CGImageSourceCreateWithURL(url as CFURL, nil),
    let image = CGImageSourceCreateImageAtIndex(source, 0, nil),
    let cropped = image.cropping(to: CGRect(x: 0, y: rows, width: image.width, height: image.height - rows)),
    let destination = CGImageDestinationCreateWithURL(url as CFURL, UTType.png.identifier as CFString, 1, nil)
else { exit(1) }
CGImageDestinationAddImage(destination, cropped, nil)
exit(CGImageDestinationFinalize(destination) ? 0 : 1)
