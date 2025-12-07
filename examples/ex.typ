#import "../kuddle.typ"

#let kdl-file = read("ex.kdl")

*typed variant:*
#let r = kuddle.parse-kdl(kdl-file)
#r

*typeless variant:*
#let rt = kuddle.parse-kdl-typeless(kdl-file)
#rt

*short variant:*
#let rs = kuddle.parse-kdl-short(kdl-file)
#rs

*typst typed variant:*
#let rty = kuddle.parse-kdl-typst(kdl-file)
#rty

*typst typed short variant:*
#let rsy = kuddle.parse-kdl-typst-short(kdl-file)
#rsy