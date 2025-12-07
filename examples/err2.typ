#import "../kuddle.typ"

// 0x80 should be a invalid utf-8 byte
#kuddle.p.parse_doc(bytes((0x80,)))