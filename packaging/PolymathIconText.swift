// Original offline CoreText renderer. A parent supervisor owns timeout/cancel/reap.
// No NSApplication, network, file selectors, or font downloading. System fonts stay on macOS.
import Foundation
import CoreGraphics
import CoreText
import AppKit

struct Input: Decodable { let text: String; let weight: Int; let color: String }
struct Header: Encodable {
    let status: String
    let width: Int?
    let height: Int?
    let renderer: String?
    let notes: [String]?
    let fonts: [String]?
    let errorClass: String?
    let message: String?
}
struct RenderFailure: Error { let code: String; let message: String }
let maxEdge = 1024
func fail(_ code: String, _ message: String) -> RenderFailure { RenderFailure(code: code, message: message) }
func rgba(_ value: String) throws -> [UInt8] {
    guard value.first == "#" else { throw fail("color", "Use a hexadecimal text color.") }
    let source = Array(value.dropFirst().utf8)
    guard [3, 4, 6, 8].contains(source.count) else { throw fail("color", "Unsupported hexadecimal color length.") }
    func digit(_ b: UInt8) throws -> UInt8 {
        switch b { case 48...57: return b-48; case 65...70: return b-55; case 97...102: return b-87
        default: throw fail("color", "Invalid hexadecimal text color.") }
    }
    var out: [UInt8] = [0,0,0,255]
    if source.count <= 4 { for i in 0..<source.count { out[i] = try digit(source[i]) * 17 } }
    else { for i in 0..<(source.count/2) { out[i] = try digit(source[i*2]) * 16 + digit(source[i*2+1]) } }
    return out
}
func validate(_ input: Input) throws {
    guard input.text.utf8.count <= 256, (1...4).contains(input.text.count),
          !input.text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty,
          !input.text.unicodeScalars.contains(where: {$0.properties.generalCategory == .control}) else {
        throw fail("text", "Use one to four visible grapheme clusters without control characters.")
    }
    guard [400,500,600,700,800,900].contains(input.weight) else { throw fail("weight", "Unsupported text weight.") }
    _ = try rgba(input.color)
}
func ignorable(_ scalar: Unicode.Scalar) -> Bool {
    let c = scalar.value
    return CharacterSet.whitespacesAndNewlines.contains(scalar) ||
        c == 0x00AD || c == 0x034F || c == 0x061C || c == 0x180E ||
        (0x200B...0x200F).contains(c) || (0x202A...0x202E).contains(c) ||
        (0x2060...0x206F).contains(c) || (0xFE00...0xFE0F).contains(c) || c == 0xFEFF ||
        (0xE0000...0xE007F).contains(c) || (0xE0100...0xE01EF).contains(c)
}
func systemFont(_ weight: Int, _ size: CGFloat) -> CTFont {
    let w: NSFont.Weight
    switch weight { case 400: w = .regular; case 500: w = .medium; case 600: w = .semibold
    case 700: w = .bold; case 800: w = .heavy; default: w = .black }
    let font = NSFont.systemFont(ofSize: size, weight: w)
    return CTFontCreateWithName(font.fontName as CFString, size, nil)
}
func shaped(_ input: Input, size: CGFloat) throws -> (CTLine, [String]) {
    let channels = try rgba(input.color)
    guard let space = CGColorSpace(name: CGColorSpace.sRGB),
          let color = CGColor(colorSpace: space, components: channels.map{CGFloat($0)/255}) else {
        throw fail("text-renderer", "Could not create the text color space.")
    }
    let font = systemFont(input.weight, size)
    let attrs: [NSAttributedString.Key: Any] = [
        NSAttributedString.Key(kCTFontAttributeName as String): font,
        NSAttributedString.Key(kCTForegroundColorAttributeName as String): color
    ]
    let attributed = NSAttributedString(string: input.text, attributes: attrs)
    let line = CTLineCreateWithAttributedString(attributed)
    var scalars: [(Int, Unicode.Scalar)] = []
    var offset = 0
    for s in input.text.unicodeScalars { scalars.append((offset,s)); offset += s.utf16.count }
    var fonts = Set<String>()
    let runs = CTLineGetGlyphRuns(line) as NSArray
    for item in runs {
        // CTLine's run array and font attributes are CoreText-owned typed objects.
        let run = item as! CTRun
        let count = CTRunGetGlyphCount(run)
        guard count <= 1024 else { throw fail("text-limit", "Shaped text has too many glyphs.") }
        var glyphs = [CGGlyph](repeating: 0, count: count)
        var indices = [CFIndex](repeating: 0, count: count)
        CTRunGetGlyphs(run, CFRange(location: 0, length: 0), &glyphs)
        CTRunGetStringIndices(run, CFRange(location: 0, length: 0), &indices)
        for i in 0..<count where glyphs[i] == 0 {
            let scalar = scalars.last(where: {$0.0 <= indices[i]})?.1
            guard let scalar, ignorable(scalar) else {
                throw fail("missing-glyph", "A visible character has no installed font glyph.")
            }
        }
        let attributes = CTRunGetAttributes(run) as NSDictionary
        if let object = attributes[kCTFontAttributeName] {
            let runFont = object as! CTFont
            fonts.insert(CTFontCopyPostScriptName(runFont) as String)
        }
    }
    guard fonts.count <= 16, fonts.allSatisfy({$0.utf8.count <= 256}) else { throw fail("text-limit", "Font fallback metadata exceeded its limit.") }
    return (line,fonts.sorted())
}
func context(_ bytes: UnsafeMutableRawPointer?, _ width: Int, _ height: Int) -> CGContext? {
    guard let space = CGColorSpace(name: CGColorSpace.sRGB) else { return nil }
    return CGContext(data: bytes, width: width, height: height, bitsPerComponent: 8, bytesPerRow: width*4,
        space: space, bitmapInfo: CGBitmapInfo.byteOrder32Big.rawValue | CGImageAlphaInfo.premultipliedLast.rawValue)
}
func render(_ input: Input) throws -> (Header, Data) {
    try validate(input)
    let (first, _) = try shaped(input, size: 512)
    guard let probe = context(nil, 8, 8) else { throw fail("text-renderer", "Could not create the text measurement context.") }
    let measured = CTLineGetImageBounds(first, probe)
    guard !measured.isNull, !measured.isInfinite, measured.width > 0, measured.height > 0 else {
        throw fail("missing-glyph", "Text contains no visible glyph ink.")
    }
    let scale = 1000 / max(measured.width, measured.height)
    let (line,fonts) = try shaped(input, size: 512*scale)
    let bounds = CTLineGetImageBounds(line, probe)
    guard bounds.origin.x.isFinite, bounds.origin.y.isFinite, bounds.width.isFinite, bounds.height.isFinite,
          bounds.width > 0, bounds.height > 0, bounds.width <= 1008, bounds.height <= 1008 else {
        throw fail("text-limit", "Text ink exceeds the bounded renderer canvas.")
    }
    let width = min(maxEdge, Int(ceil(bounds.width))+16)
    let height = min(maxEdge, Int(ceil(bounds.height))+16)
    var pixels = [UInt8](repeating: 0, count: width*height*4)
    try pixels.withUnsafeMutableBytes { storage in
        guard let ctx = context(storage.baseAddress, width, height) else { throw fail("text-renderer", "Could not allocate the text raster context.") }
        ctx.setShouldAntialias(true)
        ctx.setShouldSmoothFonts(false)
        ctx.textMatrix = .identity
        ctx.textPosition = CGPoint(x: 8-bounds.minX, y: 8-bounds.minY)
        CTLineDraw(line, ctx)
    }
    var minX=width, minY=height, maxX = -1, maxY = -1
    for y in 0..<height { for x in 0..<width where pixels[(y*width+x)*4+3] != 0 {
        minX=min(minX,x);minY=min(minY,y);maxX=max(maxX,x);maxY=max(maxY,y)
    }}
    guard maxX >= minX, maxY >= minY else { throw fail("missing-glyph", "Text produced no visible pixels; choose a visible text color.") }
    guard minX>0, minY>0, maxX<width-1, maxY<height-1 else { throw fail("text-bounds", "Text touched the renderer boundary; no clipped glyph was exported.") }
    let outputWidth=maxX-minX+1, outputHeight=maxY-minY+1
    var output=Data(capacity:outputWidth*outputHeight*4)
    for y in minY...maxY { for x in minX...maxX {
        let i=(y*width+x)*4;let a=Int(pixels[i+3])
        for c in 0..<3 { output.append(a==0 ? 0 : UInt8(min(255,(Int(pixels[i+c])*255+a/2)/a))) }
        output.append(UInt8(a))
    }}
    let header=Header(status:"ok",width:outputWidth,height:outputHeight,renderer:"macOS CoreText / installed system fonts",notes:["Emoji use installed macOS color fonts; appearance can vary with the macOS version.","Full text is shaped together and fitted using its actual visible ink bounds."],fonts:fonts,errorClass:nil,message:nil)
    return(header,output)
}
func publish(_ header: Header, _ pixels: Data) throws {
    let metadata=try JSONEncoder().encode(header)
    guard metadata.count <= 8192, pixels.count <= 4194304 else { throw fail("output-limit", "Native text output exceeded its protocol limit.") }
    var frame=Data("PICON1\r\n".utf8)
    var length=UInt32(metadata.count).littleEndian
    withUnsafeBytes(of:&length) { frame.append(contentsOf:$0) }
    frame.append(metadata);frame.append(pixels)
    try FileHandle.standardOutput.write(contentsOf:frame)
}
do {
    var data=Data()
    while true {
        let chunk=try FileHandle.standardInput.read(upToCount:4097-data.count) ?? Data()
        if chunk.isEmpty { break }
        data.append(chunk)
        guard data.count <= 4096 else { throw fail("input-limit", "Native text input exceeds 4 KiB.") }
    }
    let input=try JSONDecoder().decode(Input.self,from:data)
    let (header,pixels)=try render(input)
    try publish(header,pixels)
} catch {
    let problem=(error as? RenderFailure) ?? fail("text-renderer", "Native text could not be rendered.")
    let header=Header(status:"error",width:nil,height:nil,renderer:nil,notes:nil,fonts:nil,errorClass:problem.code,message:problem.message)
    try? publish(header,Data())
    exit(1)
}
