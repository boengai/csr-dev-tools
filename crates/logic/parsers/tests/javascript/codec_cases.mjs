// The schemas and inputs of the Protobuf Codec corpus (`codec_corpus.mjs`).

const SCALARS = `syntax = "proto3";
message M {
  string s = 1;
  bytes by = 2;
  bool b = 3;
  int32 i32 = 4;
  int64 i64 = 5;
  uint32 u32 = 6;
  uint64 u64 = 7;
  sint32 s32 = 8;
  sint64 s64 = 9;
  fixed32 f32 = 10;
  fixed64 f64 = 11;
  sfixed32 sf32 = 12;
  sfixed64 sf64 = 13;
  float fl = 14;
  double db = 15;
}`

const PERSON = `syntax = "proto3";
package demo.v1;
message Person {
  string name = 1;
  int32 age = 2;
  bool active = 3;
  repeated string tags = 4;
  Address address = 5;
  repeated Phone phones = 6;
  Status status = 7;
  map<string, int32> scores = 8;
  oneof contact {
    string email = 9;
    string handle = 10;
  }
  message Phone { string number = 1; Kind kind = 2; enum Kind { HOME = 0; WORK = 1; } }
}
message Address { string street = 1; string city = 2; }
enum Status { UNKNOWN = 0; ACTIVE = 1; INACTIVE = 2; NEG = -1; }`

const PACKED = `syntax = "proto3";
message P {
  repeated int32 a = 1;
  repeated int64 b = 2;
  repeated sint32 c = 3 ;
  repeated fixed32 d = 4;
  repeated double e = 5;
  repeated float f = 6;
  repeated bool g = 7;
  repeated bytes h = 8;
  repeated Color i = 9;
  repeated uint32 j = 10 [packed = false];
}
enum Color { RED = 0; GREEN = 1; BLUE = 2; }`

const PROTO2 = `syntax = "proto2";
message Q {
  required string r = 1;
  optional int32 o = 2 [default = 5];
  repeated int32 p = 3 [packed = true];
  reserved 20, 21;
  reserved "old";
}`

// Neither a group nor an extension range is a syntax the parser reads, so a schema
// that has one never reaches a field.
const PROTO2_GROUP = `syntax = "proto2";
message Q {
  required string r = 1;
  optional group G = 4 { optional int32 x = 1; }
}`

const PROTO2_EXTENSIONS = `syntax = "proto2";
message Q {
  required string r = 1;
  extensions 100 to 199;
}`

const NESTED = `syntax = "proto3";
message A { B b = 1; repeated B bs = 2; string name = 3;
  message B { C c = 1; int32 n = 2; message C { string deep = 1; repeated int32 xs = 2; } } }`

const SELF = `syntax = "proto3";
message A { A a = 1; int32 n = 2; repeated A kids = 3; }`

const KEYWORDS = `syntax = "proto3";
message K { string message = 1; int32 enum = 2; bool package = 3; string syntax = 4; string json_name_field = 5 [json_name = "other"]; string camel_case_name = 6; }`

const BIGID = `syntax = "proto3";
message N { int32 a = 1; int32 b = 15; int32 c = 16; int32 d = 2047; int32 e = 2048; int32 f = 536870911; int32 g = 262143; }`

const ONEOF = `syntax = "proto3";
message O { oneof kind { int32 i = 1; string s = 2; Sub sub = 3; } optional int32 opt = 4; message Sub { int32 x = 1; } }`

const MAPS = `syntax = "proto3";
message Mp { map<string,string> a = 1; map<int32,string> b = 2; map<bool,int64> c = 3; map<string,Item> d = 4; map<uint64,double> e = 5; message Item { int32 v = 1; } }`

const EMPTY = `syntax = "proto3"; message E {}`
const TWO = `syntax = "proto3"; message One { int32 a = 1; } message Two { string b = 1; One one = 2; }`
const DUP = `syntax = "proto3"; message X { int32 a = 1; message Y { int32 b = 1; } } message Y { string c = 1; }`

export const SCHEMAS = { SCALARS, PERSON, PACKED, PROTO2, PROTO2_GROUP, PROTO2_EXTENSIONS, NESTED, SELF, KEYWORDS, BIGID, ONEOF, MAPS, EMPTY, TWO, DUP }

const j = JSON.stringify

// [name, schema, message, json]
export const ENCODES = [
  ['scalars empty', SCALARS, 'M', '{}'],
  ['scalars full', SCALARS, 'M', j({ s: 'hi é中🎉', by: 'AQID', b: true, i32: 150, i64: '9223372036854775807', u32: 4294967295, u64: '18446744073709551615', s32: -2, s64: '-9223372036854775808', f32: 7, f64: '8', sf32: -9, sf64: '10', fl: 1.5, db: -2.25 })],
  ['scalars zeros', SCALARS, 'M', j({ s: 0, by: 0, b: 0, i32: 0, i64: 0, u32: 0, u64: 0, s32: 0, s64: 0, f32: 0, f64: 0, sf32: 0, sf64: 0, fl: 0, db: 0 })],
  ['scalars ones', SCALARS, 'M', j({ s: 1, by: 1, b: 1, i32: 1, i64: 1, u32: 1, u64: 1, s32: 1, s64: 1, f32: 1, f64: 1, sf32: 1, sf64: 1, fl: 1, db: 1 })],
  ['scalars strings of numbers', SCALARS, 'M', j({ i32: '12', i64: '-12', u32: '5', u64: '6', s32: '-7', s64: '-8', f32: '9', sf32: '-10', fl: '2.5', db: '-3.5' })],
  ['scalars strings of junk', SCALARS, 'M', j({ i32: 'abc' })],
  ['scalars negative i32', SCALARS, 'M', j({ i32: -1 })],
  ['scalars i32 min', SCALARS, 'M', j({ i32: -2147483648 })],
  ['scalars i32 over', SCALARS, 'M', j({ i32: 2147483648 })],
  ['scalars i32 over 2^53', SCALARS, 'M', j({ i32: 9007199254740993 })],
  ['scalars u32 negative', SCALARS, 'M', j({ u32: -1 })],
  ['scalars u32 over', SCALARS, 'M', j({ u32: 4294967296 })],
  ['scalars u64 negative', SCALARS, 'M', j({ u64: -1 })],
  ['scalars u64 float', SCALARS, 'M', j({ u64: 1.5 })],
  ['scalars i64 float', SCALARS, 'M', j({ i64: 1.5 })],
  ['scalars i32 float', SCALARS, 'M', j({ i32: 1.9 })],
  ['scalars i32 negative float', SCALARS, 'M', j({ i32: -1.9 })],
  ['scalars i64 string over', SCALARS, 'M', j({ i64: '9223372036854775808' })],
  ['scalars u64 string over', SCALARS, 'M', j({ u64: '18446744073709551616' })],
  ['scalars i64 big number', SCALARS, 'M', '{"i64": 9223372036854775807}'],
  ['scalars u64 big number', SCALARS, 'M', '{"u64": 18446744073709551615}'],
  ['scalars u64 exp', SCALARS, 'M', '{"u64": 1e19}'],
  ['scalars i64 exp', SCALARS, 'M', '{"i64": 1e3}'],
  ['scalars s32 min', SCALARS, 'M', j({ s32: -2147483648 })],
  ['scalars s32 max', SCALARS, 'M', j({ s32: 2147483647 })],
  ['scalars s64 big', SCALARS, 'M', j({ s64: '-9223372036854775808' })],
  ['scalars s64 over', SCALARS, 'M', j({ s64: '9223372036854775808' })],
  ['scalars f32 max', SCALARS, 'M', j({ f32: 4294967295 })],
  ['scalars f32 negative', SCALARS, 'M', j({ f32: -1 })],
  ['scalars sf32 min', SCALARS, 'M', j({ sf32: -2147483648 })],
  ['scalars sf64 min', SCALARS, 'M', j({ sf64: '-9223372036854775808' })],
  ['scalars float nan', SCALARS, 'M', j({ fl: 'NaN' })],
  ['scalars float inf', SCALARS, 'M', j({ fl: 'Infinity', db: '-Infinity' })],
  ['scalars float big', SCALARS, 'M', j({ fl: 1e39, db: 1e308 })],
  ['scalars float tiny', SCALARS, 'M', j({ fl: 1e-50, db: 5e-324 })],
  ['scalars float fraction', SCALARS, 'M', j({ fl: 0.1, db: 0.1 })],
  ['scalars bool strings', SCALARS, 'M', j({ b: 'true' })],
  ['scalars bool false', SCALARS, 'M', j({ b: false })],
  ['scalars bool two', SCALARS, 'M', j({ b: 2 })],
  ['scalars bool null', SCALARS, 'M', j({ b: null, s: null })],
  ['scalars bool array', SCALARS, 'M', j({ b: [true] })],
  ['scalars string object', SCALARS, 'M', j({ s: { a: 1 } })],
  ['scalars string array', SCALARS, 'M', j({ s: ['a'] })],
  ['scalars string true', SCALARS, 'M', j({ s: true })],
  ['scalars bytes base64 url', SCALARS, 'M', j({ by: '-_8' })],
  ['scalars bytes base64 padded', SCALARS, 'M', j({ by: 'QQ==' })],
  ['scalars bytes base64 unpadded', SCALARS, 'M', j({ by: 'QQ' })],
  ['scalars bytes junk', SCALARS, 'M', j({ by: '!!!' })],
  ['scalars bytes hex', SCALARS, 'M', j({ by: '0a0b' })],
  ['scalars bytes empty', SCALARS, 'M', j({ by: '' })],
  ['scalars bytes number', SCALARS, 'M', j({ by: 5 })],
  ['scalars bytes array', SCALARS, 'M', j({ by: [1, 2, 3] })],
  ['scalars string empty', SCALARS, 'M', j({ s: '' })],
  ['scalars string long', SCALARS, 'M', j({ s: 'x'.repeat(300) })],
  ['scalars string very long', SCALARS, 'M', j({ s: 'y'.repeat(20000) })],
  ['scalars string astral', SCALARS, 'M', j({ s: '😀😀' })],
  ['scalars string lone surrogate', SCALARS, 'M', '{"s": "\\ud800"}'],
  ['scalars unknown field', SCALARS, 'M', j({ nope: 1, s: 'a' })],
  ['scalars not an object', SCALARS, 'M', '[1,2]'],
  ['scalars a number', SCALARS, 'M', '5'],
  ['scalars a string', SCALARS, 'M', '"x"'],
  ['scalars null', SCALARS, 'M', 'null'],
  ['scalars empty text', SCALARS, 'M', ''],
  ['scalars blank text', SCALARS, 'M', '   '],
  ['scalars bad json', SCALARS, 'M', '{"s": }'],
  ['scalars truncated json', SCALARS, 'M', '{"s": "abc'],
  ['scalars trailing comma', SCALARS, 'M', '{"s": "a",}'],
  ['scalars single quotes', SCALARS, 'M', "{'s': 'a'}"],
  ['scalars trailing text', SCALARS, 'M', '{"s": "a"} x'],
  ['scalars duplicate key', SCALARS, 'M', '{"s": "a", "s": "b"}'],
  ['scalars bom', SCALARS, 'M', '﻿{"s": "a"}'],
  ['scalars padded json', SCALARS, 'M', '  \n {"s": "a"} \n '],
  ['scalars field by json name', KEYWORDS, 'K', j({ message: 'a', enum: 1, package: true, syntax: 'b' })],
  ['keywords json_name', KEYWORDS, 'K', j({ json_name_field: 'a', other: 'b', camel_case_name: 'c', camelCaseName: 'd' })],
  ['person full', PERSON, 'Person', j({ name: 'Alice', age: 30, active: true, tags: ['a', 'b'], address: { street: '1 Main', city: 'X' }, phones: [{ number: '1', kind: 'WORK' }, { number: '2', kind: 0 }], status: 'ACTIVE', scores: { a: 1, b: 2 }, email: 'a@b.c' })],
  ['person empty', PERSON, 'Person', '{}'],
  ['person enum number', PERSON, 'Person', j({ status: 2 })],
  ['person enum negative', PERSON, 'Person', j({ status: 'NEG' })],
  ['person enum unknown name', PERSON, 'Person', j({ status: 'NOPE' })],
  ['person enum unknown number', PERSON, 'Person', j({ status: 99 })],
  ['person enum string number', PERSON, 'Person', j({ status: '1' })],
  ['person enum lowercase', PERSON, 'Person', j({ status: 'active' })],
  ['person enum bool', PERSON, 'Person', j({ status: true })],
  ['person enum null', PERSON, 'Person', j({ status: null })],
  ['person nested enum', PERSON, 'Phone', j({ number: '5', kind: 'WORK' })],
  ['person nested enum unknown', PERSON, 'Phone', j({ kind: 'WORKS' })],
  ['person oneof both', PERSON, 'Person', j({ email: 'a', handle: 'b' })],
  ['person oneof handle', PERSON, 'Person', j({ handle: 'h' })],
  ['person repeated not array', PERSON, 'Person', j({ tags: 'a' })],
  ['person repeated of numbers', PERSON, 'Person', j({ tags: [1, 2] })],
  ['person repeated empty', PERSON, 'Person', j({ tags: [] })],
  ['person repeated null element', PERSON, 'Person', j({ tags: [null, 'a'] })],
  ['person repeated messages', PERSON, 'Person', j({ phones: [{}, { number: 'z' }, null] })],
  ['person message not object', PERSON, 'Person', j({ address: 'x' })],
  ['person message array', PERSON, 'Person', j({ address: [] })],
  ['person message null', PERSON, 'Person', j({ address: null })],
  ['person message empty', PERSON, 'Person', j({ address: {} })],
  ['person map', PERSON, 'Person', j({ scores: { a: 1 } })],
  ['person map empty', PERSON, 'Person', j({ scores: {} })],
  ['person map array', PERSON, 'Person', j({ scores: [1] })],
  ['person map bad value', PERSON, 'Person', j({ scores: { a: 'x' } })],
  ['person unknown message', PERSON, 'Nope', '{}'],
  ['person full name', PERSON, 'demo.v1.Person', '{}'],
  ['person leading dot', PERSON, '.Person', '{}'],
  ['person empty name', PERSON, '', '{}'],
  ['person case', PERSON, 'person', '{}'],
  ['person address', PERSON, 'Address', j({ street: 's', city: 'c' })],
  ['packed all', PACKED, 'P', j({ a: [1, -1, 300], b: ['1', -2], c: [-1, 1], d: [1, 2], e: [1.5, 2.5], f: [0.5], g: [true, false], h: ['AQ==', 'Ag=='], i: ['GREEN', 2], j: [1, 2, 3] })],
  ['packed empty', PACKED, 'P', j({ a: [], e: [] })],
  ['packed one', PACKED, 'P', j({ a: [7] })],
  ['packed bad element', PACKED, 'P', j({ a: [1, 'x'] })],
  ['packed null element', PACKED, 'P', j({ a: [1, null] })],
  ['packed non array', PACKED, 'P', j({ a: 5 })],
  ['packed unpacked', PACKED, 'P', j({ j: [1, 2] })],
  ['packed big', PACKED, 'P', j({ a: Array.from({ length: 500 }, (_, i) => i * 1000 - 5000) })],
  ['proto2 all', PROTO2, 'Q', j({ r: 'a', o: 3, p: [1, 2] })],
  ['proto2 group', PROTO2_GROUP, 'Q', j({ r: 'a', G: { x: 1 } })],
  ['proto2 extensions', PROTO2_EXTENSIONS, 'Q', j({ r: 'a' })],
  ['proto2 required missing', PROTO2, 'Q', '{}'],
  ['proto2 default', PROTO2, 'Q', j({ r: 'a' })],
  ['nested deep', NESTED, 'A', j({ b: { c: { deep: 'd', xs: [1, 2] }, n: 3 }, bs: [{ n: 1 }, { c: { deep: 'e' } }], name: 'n' })],
  ['nested inner by name', NESTED, 'B', j({ n: 1 })],
  ['nested innermost', NESTED, 'C', j({ deep: 'x' })],
  ['self nested', SELF, 'A', j({ a: { a: { n: 1 }, n: 2 }, n: 3, kids: [{ n: 1 }, { a: { n: 2 } }] })],
  ['bigid all', BIGID, 'N', j({ a: 1, b: 2, c: 3, d: 4, e: 5, f: 6, g: 7 })],
  ['oneof sub', ONEOF, 'O', j({ sub: { x: 1 }, opt: 0 })],
  ['oneof several', ONEOF, 'O', j({ i: 1, s: 'a' })],
  ['oneof optional zero', ONEOF, 'O', j({ opt: 0 })],
  ['maps all', MAPS, 'Mp', j({ a: { k: 'v', l: 'w' }, b: { 1: 'x', '-2': 'y' }, c: { true: 1, false: 2 }, d: { k: { v: 1 } }, e: { 18446744073709551615: 1.5 } })],
  ['maps bad key', MAPS, 'Mp', j({ b: { x: 'y' } })],
  ['empty message', EMPTY, 'E', '{}'],
  ['empty message with data', EMPTY, 'E', j({ a: 1 })],
  ['two nested', TWO, 'Two', j({ b: 'x', one: { a: 1 } })],
  ['dup names y', DUP, 'Y', j({ b: 1, c: 'z' })],
  ['dup names x', DUP, 'X', j({ a: 1 })],
]

export const FORMATS = ['base64', 'hex', 'binary']

// Schemas that are not usable, and what the codec says of each.
export const BAD_SCHEMAS = [
  ['empty', ''],
  ['blank', '  \n\t '],
  ['junk', 'hello world'],
  ['no message', 'syntax = "proto3";'],
  ['truncated', 'message M { int32 a = 1;'],
  ['unknown type', 'message M { Nope a = 1; }'],
  ['duplicate number', 'message M { int32 a = 1; int32 b = 1; }'],
  ['duplicate name', 'message M { int32 a = 1; int32 a = 2; }'],
  ['number zero', 'message M { int32 a = 0; }'],
  ['number too big', 'message M { int32 a = 536870912; }'],
  ['reserved range', 'message M { int32 a = 19000; }'],
  ['negative number', 'message M { int32 a = -1; }'],
  ['no number', 'message M { int32 a; }'],
  ['bad syntax statement', 'syntax = "proto4"; message M { int32 a = 1; }'],
  ['import', 'syntax = "proto3"; import "other.proto"; message M { int32 a = 1; }'],
  ['option', 'syntax = "proto3"; option java_package = "x"; message M { option deprecated = true; int32 a = 1 [deprecated = true]; }'],
  ['service', 'syntax = "proto3"; message M { int32 a = 1; } service S { rpc F (M) returns (M); }'],
  ['comments', '// c\nsyntax = "proto3"; /* b */ message M { int32 a = 1; // x\n }'],
  ['unicode name', 'message M { int32 é = 1; }'],
  ['proto3 required', 'syntax = "proto3"; message M { required int32 a = 1; }'],
  ['proto3 default', 'syntax = "proto3"; message M { int32 a = 1 [default = 2]; }'],
  ['enum no zero', 'syntax = "proto3"; message M { E e = 1; } enum E { A = 1; }'],
  ['enum alias', 'syntax = "proto3"; message M { E e = 1; } enum E { option allow_alias = true; A = 0; B = 0; }'],
  ['empty enum', 'message M { E e = 1; } enum E { }'],
  ['bom', '﻿message M { int32 a = 1; }'],
]

// Wire inputs, as hex, for decode against a schema.
export const WIRE = [
  ['empty', ''],
  ['one varint', '0805'],
  ['two fields', '0a0141 1003'.replace(' ', '')],
  ['unknown field varint', '7805'],
  ['unknown field len', '7a03616263'],
  ['unknown field fixed32', '7d01020304'],
  ['unknown field fixed64', '7901020304050607 08'.replace(' ', '')],
  ['unknown group', '7b087c'],
  ['group start only', '7b'],
  ['end group', '0c'],
  ['tag zero', '00'],
  ['field zero', '0005'],
  ['wire 6', '0e'],
  ['wire 7', '0f'],
  ['truncated varint', '08ff'],
  ['truncated len', '0a05616263'],
  ['len over', '0aff616263'],
  ['len huge', '0affffffffff0f'],
  ['len negative', '0affffffffffffffffff01'],
  ['overlong varint', '08ffffffffffffffffffff01'],
  ['varint 10 bytes', '08ffffffffffffffffff01'],
  ['varint 11 bytes', '08ffffffffffffffffffff7f'],
  ['varint 5 bytes', '08ffffffff0f'],
  ['varint 5 bytes big', '08ffffffff7f'],
  ['varint noncanonical', '088080808000'],
  ['negative int32 ten bytes', '08ffffffffffffffffff01'],
  ['int32 five bytes negative', '08ffffffff0f'],
  ['string valid', '0a05 68656c6c6f'.replace(' ', '')],
  ['string invalid utf8', '0a02ffc0'],
  ['string overlong utf8', '0a02c080'],
  ['string surrogate utf8', '0a03eda080'],
  ['string empty', '0a00'],
  ['bool true', '1801'],
  ['bool two', '1802'],
  ['bool large', '18ff7f'],
  ['wrong wire type string as varint', '0805'],
  ['wrong wire type int as len', '1203616263'],
  ['wrong wire type int as fixed32', '1d00000000'],
  ['wrong wire type string as fixed64', '09 0000000000000000'.replace(' ', '')],
  ['fixed32 short', '5501 02'.replace(' ', '')],
  ['fixed64 short', '590102030405'],
  ['floats', '75000080bf 79000000000000f0bf'.replace(' ', '')],
  ['float nan', '750000c07f 79000000000000f87f'.replace(' ', '')],
  ['float inf', '750000807f 79000000000000f07f'.replace(' ', '')],
  ['float subnormal', '7501000000 790100000000000000'.replace(' ', '')],
  ['float negative zero', '7500000080'],
  ['double negative zero', '790000000000000080'],
  ['fixed 64 big', '59ffffffffffffffff'],
  ['sfixed64 negative', '69ffffffffffffffff'],
  ['sfixed32 negative', '65ffffffff'],
  ['sint32', '4003'],
  ['sint32 neg', '4001'],
  ['sint32 big', '40ffffffff0f'],
  ['sint64 big', '48ffffffffffffffffff01'],
  ['sint64 min', '48ffffffffffffffff7f'],
  ['int64 max', '28ffffffffffffffff7f'],
  ['int64 min', '288080808080808080 8001'.replace(' ', '')],
  ['uint64 max', '38ffffffffffffffffff01'],
  ['uint32 big', '30ffffffff0f'],
  ['uint32 over', '30ffffffffff01'],
  ['repeated unpacked', '2201 0a 2201 0b'.replace(/ /g, '')],
  ['same field twice', '0a01410a0142'],
  ['same scalar twice', '08010802'],
  ['bytes', '1203010203'],
  ['empty message field', '2a00'],
  ['nested', '2a05 0a03 616263'.replace(/ /g, '')],
  ['nested truncated', '2a05 0a09 616263'.replace(/ /g, '')],
  ['nested bad', '2a02 08'.replace(/ /g, '')],
  ['nested wrong wire', '2805'],
  ['enum known', '3801'],
  ['enum unknown', '3863'],
  ['enum negative', '38ffffffffffffffffff01'],
  ['enum big', '38ffffffff0f'],
  ['packed varints', '0a03010203'],
  ['packed mixed', '0a03010203 0804'.replace(' ', '')],
  ['packed truncated', '0a02 01 80'.replace(/ /g, '')],
  ['packed fixed', '22 08 0100000002000000'.replace(/ /g, '')],
  ['packed fixed odd', '22 05 0100000002'.replace(/ /g, '')],
  ['packed double', '2a 10 000000000000f03f 0000000000000040'.replace(/ /g, '')],
  ['map entry', '42 07 0a01 61 1202 6162'.replace(/ /g, '')],
  ['map entry key only', '4203 0a0161'],
  ['map entry empty', '4200'],
  ['map duplicate', '4207 0a016110 01 4207 0a016110 02'.replace(/ /g, '')],
  ['oneof both', '4a0161 5201 62'.replace(' ', '')],
  ['high field', 'f8ffffff0f05'],
  ['max field', 'f8ffffff0f 05'.replace(' ', '')],
  ['field over max', 'f8ffffffff0f05'],
  ['tag five bytes', '8080808010 05'.replace(' ', '')],
  ['trailing zero', '0805 00'.replace(' ', '')],
  ['trailing garbage', '0805ff'],
  ['whitespace', '08 05'],
  ['newline', '08\n05'],
  ['uppercase', '0A0141'],
  ['0x prefix', '0x0805'],
  ['odd', '080'],
  ['nonhex', '08zz'],
  ['hex with dashes', '08-05'],
  ['hex trailing space', '0805 '],
  ['hex leading space', ' 0805'],
  ['big varint stream', '08' + '80'.repeat(200) + '01'],
  // A length or a tag that is 2^32 more than a small one: `main` reads both as
  // 32-bit numbers on wasm32.
  ['len wraps to zero', '0a8080808010'],
  ['len wraps to one', '0a81808080104141'],
  ['len wraps to three', '0a838080801041424344'],
  ['len wraps to the rest', '0a838080801041'],
  ['len wraps by two', '0a8080808020'],
  ['len wraps in a message', '2a8080808010'],
  ['len wraps in packed', '0a82808080100102'],
  ['tag field wraps to one', '88808080800805'],
  ['tag field wraps to one len', '8a8080808008' + '0141'],
  ['tag field over 32 bits', '8080808080800105'],
  ['tag wire type high bits', '0805' + '0f'],
  ['enum wraps', '38808080801001'],
  ['int32 wraps', '20ffffffff1f'],
  ['uint32 wraps', '30808080801001'],
]

export const RAW_INPUTS = [
  ['empty', ''],
  ['spaces', '   '],
  ['plain', 'hello'],
  ['base64 ok', 'CgFBEAM='],
  ['base64 unpadded', 'CgFBEAM'],
  ['base64 over padded', 'CgFBEAM=='],
  ['base64 middle padding', 'Cg=NBQUE='],
  ['base64 whitespace', 'CgFB EAM='],
  ['base64 newline', 'CgFB\nEAM='],
  ['base64 url alphabet', '-_-_'],
  ['base64 url alphabet 2', 'CgFBEA-_'],
  ['base64 plus slash', '+/+/'],
  ['base64 junk', '!!!invalid-base64!!!'],
  ['base64 one char', 'A'],
  ['base64 five chars', 'ABCDE'],
  ['base64 trailing bits', 'CgFBEAN='],
  ['base64 only padding', '===='],
  ['base64 nonascii', 'CgFBé'],
  ['base64 emoji', '😀'],
  ['binary byte values', '\u0008\u0005'],
  ['binary high', '\u0008ÿ'],
  ['binary over 255', '\u0008ą'],
  ['binary astral', '\u0008😀'],
  ['binary nul', '\u0000'],
  ['hex ok', '0805'],
  ['hex upper', '0A0141'],
]

export const DECODE_SCHEMAS = [
  ['scalars', SCALARS, 'M'],
  ['person', PERSON, 'Person'],
  ['packed', PACKED, 'P'],
  ['nested', NESTED, 'A'],
  ['self', SELF, 'A'],
  ['maps', MAPS, 'Mp'],
  ['oneof', ONEOF, 'O'],
  ['empty', EMPTY, 'E'],
  ['proto2', PROTO2, 'Q'],
  ['bigid', BIGID, 'N'],
]

// The message that each wire case is read against (by number of fields it fits).
export const MESSAGE_FOR_WIRE = [
  ['scalars', SCALARS, 'M'],
  ['person', PERSON, 'Person'],
  ['packed', PACKED, 'P'],
  ['maps', MAPS, 'Mp'],
  ['self', SELF, 'A'],
]

// Templates for inputs too big to write out.
export const TEMPLATES = {
  // A message nested `n` deep in the schema, as the data nests: `a = 1` in `A`.
  selfDepthHex: (n) => {
    // each level: tag 0a, length, then the inner bytes
    let body = '1001'
    for (let i = 0; i < n; i += 1) {
      const len = body.length / 2
      const lenHex = varintHex(len)
      body = '0a' + lenHex + body
    }
    return body
  },
  jsonDepth: (n) => '{"a":'.repeat(n) + '{}' + '}'.repeat(n),
  jsonArrayDepth: (n) => '['.repeat(n) + ']'.repeat(n),
  bigHex: (n) => '0a' + varintHex(n) + '41'.repeat(n),
  manyFields: (n) => '0801'.repeat(n),
  manyRepeated: (n) => '2201' + '0a'.repeat(0) + '2a00'.repeat(n),
  wideJson: (n) => `{"tags": [${Array.from({ length: n }, (_, i) => `"t${i}"`).join(',')}]}`,
  manyUnknown: (n) => '7805'.repeat(n),
  schemaDepth: (n) => 'message A { '.repeat(n) + 'int32 a = 1;' + ' }'.repeat(n),
  schemaMany: (n) => Array.from({ length: n }, (_, i) => `message M${i} { int32 a = 1; }`).join('\n'),
  schemaFields: (n) => `message M { ${Array.from({ length: n }, (_, i) => `int32 f${i} = ${i + 1};`).join(' ')} }`,
}

export function varintHex(value) {
  let n = BigInt(value)
  let out = ''
  do {
    let byte = Number(n & 0x7fn)
    n >>= 7n
    if (n > 0n) byte |= 0x80
    out += byte.toString(16).padStart(2, '0')
  } while (n > 0n)
  return out
}
