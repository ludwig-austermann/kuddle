#import "../kuddle.typ"

#let kdl-file = kuddle.parse-kdl-typst-minimal(read("full.kdl"))

= Example

#circle(
  stroke: kdl-file.config.at("stroke").at(0),
  fill: kdl-file.config.at("color").at(0),
)

#kdl-file