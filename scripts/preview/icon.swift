// Örnek oyunların Finder simgeleri. Kıyıda pirinç levha, iki başlangıç
// oyununda bakır küre, odalarda plak ve dil kısaltması.
import CoreGraphics
import Foundation
import ImageIO

let destination = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
let game=CommandLine.arguments[2]
let space=CGColorSpace(name:CGColorSpace.sRGB)!
func color(_ value:Int,_ alpha:CGFloat=1)->CGColor {
    CGColor(colorSpace:space,components:[CGFloat((value>>16)&255)/255,
      CGFloat((value>>8)&255)/255,CGFloat(value&255)/255,alpha])!
}
func point(_ x:CGFloat,_ y:CGFloat)->CGPoint { CGPoint(x:x,y:y) }

func draw(_ n:Int) -> CGImage {
    let ctx=CGContext(data:nil,width:n,height:n,bitsPerComponent:8,bytesPerRow:4*n,
        space:space,bitmapInfo:CGImageAlphaInfo.premultipliedLast.rawValue)!
    let scale=CGFloat(n)/1024
    ctx.translateBy(x:0,y:CGFloat(n))
    ctx.scaleBy(x:scale,y:-scale)
    let tile=CGPath(roundedRect:CGRect(x:100,y:100,width:824,height:824),
        cornerWidth:187,cornerHeight:187,transform:nil)
    func circle(_ x:CGFloat,_ y:CGFloat,_ r:CGFloat)->CGPath {
        CGPath(ellipseIn:CGRect(x:x-r,y:y-r,width:r*2,height:r*2),transform:nil)
    }
    func gradient(_ path:CGPath,_ colors:[Int],_ start:CGPoint,_ end:CGPoint){
        ctx.saveGState()
        ctx.addPath(path)
        ctx.clip()
        let g=CGGradient(colorsSpace:space,colors:colors.map{color($0)} as CFArray,locations:nil)!
        ctx.drawLinearGradient(g,start:start,end:end,options:[.drawsBeforeStartLocation,.drawsAfterEndLocation])
        ctx.restoreGState()
    }
    func path(_ points:[CGPoint],_ width:CGFloat,_ paint:Int){
        ctx.setLineJoin(.round)
        ctx.setLineCap(.round)
        ctx.setStrokeColor(color(paint))
        ctx.setLineWidth(width)
        ctx.addLines(between:points)
        ctx.strokePath()
    }
    ctx.saveGState()
    ctx.setShadow(offset:CGSize(width:0,height:-15*scale),blur:20*scale,color:color(0x000000,0.32))
    ctx.addPath(tile)
    ctx.fillPath()
    ctx.restoreGState()
    if game=="shore" {
        gradient(tile,[0x308692,0x0d4453,0x062032],point(280,110),point(610,911))
        gradient(circle(512,512,339),[0xffffce,0xf1ac53,0x93401e,0xf5b66b],point(326,182),point(713,826))
        gradient(circle(512,512,297),[0x082c38,0x125868],point(532,212),point(512,790))
        let ivory=0xffecc2
        path([point(512,308),point(512,711)],34,ivory)
        for i in 0...2 {
            let y=CGFloat(311+i*113), w=CGFloat(96+i*37)
            path([point(512-w,y+w*0.78),point(512,y),point(512+w,y+w*0.78)],38,ivory)
        }
    } else {
        let ts = game=="ts" || game=="rooms"
        let colors=ts ? [0x3a96ba,0x174d6d,0x102a45] : [0xbd6649,0x702a26,0x401626]
        if game.hasPrefix("rooms") {
            let walnut=ts ? [0x428177,0x185250,0x062226] : [0xcf774b,0x883e2c,0x411d1b]
            gradient(tile,walnut,point(238,124),point(700,894))
            gradient(circle(502,383,222),[0x141118,0x544441,0x131316,0x242226],point(372,216),point(624,578))
            ctx.setStrokeColor(color(0xf6dfa9,0.26))
            ctx.setLineWidth(4)
            for r:CGFloat in [114,134,159,185,203] {ctx.addPath(circle(502,383,r));ctx.strokePath()}
            gradient(circle(502,383,86),[0xffdd82,0xe77631],point(457,301),point(550,463))
            ctx.addPath(circle(502,383,16));ctx.setFillColor(color(0x1e181b));ctx.fillPath()
            ctx.setLineCap(.round)
            path([point(762,224),point(762,412),point(661,502)],22,0xf8deab)
            path([point(680,487),point(642,521)],39,0xffdd82)
        } else {
            gradient(tile,colors,point(300,60),point(724,882))
            gradient(circle(512,378,207),[0xfff6dc,0xfcb85f,0xd25d22,0x75162a],point(456,232),point(532,548))
        }
        let ivory=0xeef9ff
        if ts{
            path([point(335,661),point(471,661)],37,ivory)
            path([point(403,661),point(403,811)],37,ivory)
        } else {
            path([point(344,811),point(344,661),point(446,661),point(472,686),point(472,716),
                  point(446,739),point(344,739)],34,ivory)
            path([point(402,739),point(470,811)],34,ivory)
        }
        path([point(677,661),point(574,661),point(551,688),point(551,714),point(574,735),
              point(656,735),point(679,758),point(679,787),point(656,811),point(544,811)],34,ivory)
    }
    return ctx.makeImage()!
}

for size in [16,32,128,256,512] {
    for factor in [1,2] {
        let file="icon_\(size)x\(size)"+(factor==2 ? "@2x":"")+".png"
        let dest=CGImageDestinationCreateWithURL(destination.appendingPathComponent(file) as CFURL,
            "public.png" as CFString,1,nil)!
        CGImageDestinationAddImage(dest,draw(size*factor),nil)
        precondition(CGImageDestinationFinalize(dest))
    }
}
