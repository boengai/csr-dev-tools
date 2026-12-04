// The schemas of the Protobuf to JSON corpus (corpus.mjs): the ones written by
// hand, and the templates of the ones too big to keep (`big` in tests/javascript.rs
// builds them again from the same templates).

export const SAMPLE = `syntax = "proto3";

package example;

message Person {
  string name = 1;
  int32 age = 2;
  bool active = 3;
  repeated string tags = 4;
  Address address = 5;
  Status status = 6;
  map<string, string> metadata = 7;

  enum Status {
    UNKNOWN = 0;
    ACTIVE = 1;
    INACTIVE = 2;
  }
}

message Address {
  string street = 1;
  string city = 2;
  string zip_code = 3;
  string country = 4;
}

message Order {
  string order_id = 1;
  Person customer = 2;
  repeated OrderItem items = 3;
  double total = 4;
  int64 created_at = 5;
}

message OrderItem {
  string product_name = 1;
  int32 quantity = 2;
  float price = 3;
}

enum PaymentMethod {
  CREDIT_CARD = 0;
  DEBIT_CARD = 1;
  PAYPAL = 2;
  CRYPTO = 3;
}`

export const HAND = [
  ['sample', SAMPLE],
  ['proto2 required optional repeated', 'syntax = "proto2";\nmessage Legacy {\n  required string name = 1;\n  optional int32 age = 2 [default = 7];\n  repeated string tags = 3;\n  optional Kind kind = 4 [default = B];\n  enum Kind { A = 1; B = 2; }\n}'],
  ['proto3 optional', 'syntax = "proto3";\nmessage M { optional string a = 1; optional E e = 2; enum E { X = 0; Y = 1; } }'],
  ['nested three deep', 'message A { message B { message C { string c = 1; enum E { Z = 0; } E e = 2; } C c = 1; } B b = 1; }'],
  ['oneof', 'syntax = "proto3";\nmessage T {\n  oneof test_oneof {\n    string name = 1;\n    int32 id = 2;\n    Sub sub = 4;\n  }\n  string other = 3;\n}\nmessage Sub { string x = 1; }'],
  ['oneof with option', 'message T { oneof o { option deprecated = true; string a = 1; int32 b = 2; } }'],
  ['maps', 'message M { map<string, int32> scores = 1; map<int32, string> labels = 2; map<string, Inner> inners = 3; map<string, E> es = 4; message Inner { string s = 1; } enum E { A = 0; } }'],
  ['repeated enums and messages', 'message M { repeated E es = 1; repeated Inner inners = 2; E one = 3; Inner inner = 4; } message Inner { E e = 1; string s = 2; } enum E { A = 0; B = 1; }'],
  ['enum negative and lowest', 'enum E { B = 2; A = 1; NEG = -1; ZERO = 0; } message M { E e = 1; }'],
  ['enum alias', 'enum E { option allow_alias = true; A = 0; B = 0; C = 1; } message M { E e = 1; }'],
  ['enum value options', 'enum E { A = 0 [deprecated = true]; B = 1 [(my.opt) = "x"]; } message M { E e = 1; }'],
  ['enum dup short names', 'message A { enum Kind { X = 0; Y = 1; } Kind k = 1; } message B { enum Kind { P = 0; Q = 1; } Kind k = 1; }'],
  ['enum empty', 'enum E { } message M { E e = 1; }'],
  ['message empty', 'message M {}'],
  ['no messages only enum', 'enum E { A = 0; }'],
  ['only syntax', 'syntax = "proto3";'],
  ['only package', 'package a.b.c;'],
  ['package dotted', 'syntax = "proto3";\npackage a.b.c;\nmessage M { N n = 1; } message N { string s = 1; }'],
  ['absolute type reference', 'package pkg;\nmessage M { .pkg.N n = 1; pkg.N m = 2; } message N { string s = 1; }'],
  ['unresolved type', 'message M { Missing m = 1; other.Pkg.Type t = 2; string s = 3; }'],
  ['self reference', 'message Tree { string v = 1; Tree left = 2; Tree right = 3; repeated Tree children = 4; }'],
  ['mutual reference', 'message A { B b = 1; string a = 2; } message B { A a = 1; string b = 2; }'],
  ['three way cycle', 'message A { B b = 1; } message B { C c = 1; } message C { A a = 1; B b = 2; }'],
  ['diamond', 'message A { B b = 1; C c = 2; } message B { D d = 1; } message C { D d = 1; } message D { string s = 1; }'],
  ['same short name in two scopes', 'message A { message Item { string inner = 1; } Item i = 1; } message Item { string outer = 1; int32 n = 2; }'],
  ['same name twice', 'message A { string a = 1; } message A { string b = 1; }'],
  ['imports and options', 'syntax = "proto3";\nimport "google/protobuf/any.proto";\nimport public "other.proto";\nimport weak "w.proto";\noption java_package = "com.example";\noption (my.opt) = { a: 1 };\nmessage M { string a = 1 [deprecated = true, json_name = "A"]; }'],
  ['comments', '// leading\nsyntax = "proto3"; /* block */\n/* multi\nline */\nmessage M { // trailing\n  string a = 1; /* mid */ int32 b = 2; // end\n}\n// last'],
  ['reserved and extensions', 'message M { reserved 2, 15, 9 to 11; reserved "foo", "bar"; extensions 100 to 199; string a = 1; }'],
  ['extend', 'message M { extensions 100 to max; }\nextend M { optional string x = 100; }'],
  ['service', 'syntax = "proto3";\nservice S { rpc Do (Req) returns (Res); rpc Stream (stream Req) returns (stream Res) { option deprecated = true; } }\nmessage Req { string a = 1; } message Res { string b = 1; }'],
  ['camel case names', 'message M { string foo_bar_baz = 1; string a_1b = 2; string _x = 3; string X_y = 4; string fooBar = 5; string foo__bar = 6; string a_ = 7; string ABC_DEF = 8; }'],
  ['colliding camel names', 'message M { string foo_bar = 1; int32 fooBar = 2; }'],
  ['keyword names', 'message message { string message = 1; string enum = 2; string map = 3; string package = 4; string syntax = 5; string option = 6; }'],
  ['big field numbers', 'message M { string a = 4294967295; string b = 4294967296; string c = 0x10; string d = 0777; int32 e = 18446744073709551615; }'],
  ['single quoted syntax', "syntax = 'proto3';\nmessage M { string a = 1; }"],
  ['edition', 'edition = "2023";\nmessage M { string a = 1; }'],
  ['group', 'message M { optional group G = 1 { optional int32 a = 2; } }'],
  ['unicode in comments and options', '// héllo 😀\nmessage M { string a = 1 [(x) = "é😀"]; /* ✓ */ }'],
  ['crlf', 'syntax = "proto3";\r\nmessage M {\r\n  string a = 1;\r\n  E e = 2;\r\n}\r\nenum E { A = 0; }\r\n'],
  ['semicolons', 'message M { ; string a = 1;; ; } ;'],
  ['all scalars', 'message S { string s = 1; bool b = 2; int32 i32 = 3; int64 i64 = 4; uint32 u32 = 5; uint64 u64 = 6; sint32 si32 = 7; sint64 si64 = 8; fixed32 f32 = 9; fixed64 f64 = 10; sfixed32 sf32 = 11; sfixed64 sf64 = 12; float fl = 13; double db = 14; bytes bt = 15; }'],
  ['whitespace around', '\n\n   message M { string a = 1; }   \n\n'],
  ['wide names', 'message ' + 'A'.repeat(300) + ' { string ' + 'b'.repeat(300) + ' = 1; }'],
  ['names order', 'message b {} message B {} message a {} message A {} message _x {} message x1 {} message X1 {} message x10 {} message x2 {} message a_b {} message aB {} message Ab {} enum e {} enum f {}'],
  ['error non-ascii name', 'message É {}'],
  // Source that stops, or is wrong: the schema is an error.
  ['error empty', ''],
  ['error invalid', 'message { invalid }'],
  ['error invalid field', 'syntax = "proto3";\n\nmessage Test {\n  string name = 1;\n  invalid_syntax here;\n}'],
  ['error missing semicolon', 'message M {\n  string a = 1\n  string b = 2;\n}'],
  ['error missing number', 'message M { string a = ; }'],
  ['error missing brace', 'message M { string a = 1;'],
  ['error extra brace', 'message M { string a = 1; } }'],
  ['error unterminated string', 'syntax = "proto3;\nmessage M {}'],
  ['error unterminated comment', 'message M { /* never ends'],
  ['error stray character', 'message M { string a = 1; @ }'],
  ['error number then letters', 'message M { string a = 1x; }'],
  ['error enum value no number', 'enum E { A; }'],
  ['error map one arg', 'message M { map<string> m = 1; }'],
  ['error oneof empty name', 'message M { oneof { string a = 1; } }'],
  ['error late line', '\n\n\n\n\nmessage M {\n\n  string = 1;\n}'],
  ['error option unterminated', 'message M { string a = 1 [deprecated = true; }'],
  ['error nested unterminated', 'message A { message B { message C { string c = 1; } }'],
]

// The statements of #329, stopped partway.
export const STOPS = [
  'syntax =', 'syntax', 'package', 'package a.', 'package a', 'message', 'message A', 'message A {', 'message A { int32', 'message A { int32 a', 'message A { int32 a =',
  'message A { int32 a = 1', 'message A { map<', 'message A { map<string', 'message A { map<string,', 'message A { map<string, int32>', 'message A { map<string, int32> m',
  'message A { oneof', 'message A { oneof o {', 'message A { oneof o { string a = 1;', 'message A { repeated', 'message A { optional', 'message A { enum', 'message A { enum E {',
  'enum', 'enum E', 'enum E {', 'enum E { A', 'enum E { A =', 'enum E { A = 0', 'import', 'import "', 'import public', 'option', 'option x =', 'service', 'service S', 'service S {',
  'service S { rpc', 'service S { rpc F', 'service S { rpc F (', 'service S { rpc F (A) returns', 'service S { rpc F (A) returns (B)', 'extend', 'extend M {', 'reserved', 'message A { reserved',
  'message A { extensions 1 to', 'message A { string a = 1 [', 'message A { string a = 1 [x', 'message A { string a = 1 [x =',
]

// Templates, built by `big` in tests/javascript.rs. `n` is the size.
export const TEMPLATES = {
  // `n` messages, each with two fields of the next: a tree of 2^n samples.
  fan: (n) => {
    let source = ''
    for (let i = 0; i < n; i += 1) source += `message M${i} { M${i + 1} a = 1; M${i + 1} b = 2; }\n`
    return `${source}message M${n} { int32 x = 1; }`
  },
  // `n` messages, each with a field of the next: a sample `n` levels deep.
  chain: (n) => {
    let source = ''
    for (let i = 0; i < n; i += 1) source += `message M${i} { M${i + 1} a = 1; }\n`
    return `${source}message M${n} { int32 x = 1; }`
  },
  // `n` messages declared inside each other.
  nest: (n) => `${'message M { '.repeat(n)}string a = 1;${' }'.repeat(n)}`,
  // `n` messages side by side.
  wide: (n) => Array.from({ length: n }, (_, i) => `message M${i} { string a = 1; }`).join('\n'),
  // One message of `n` fields.
  fields: (n) => `message M { ${Array.from({ length: n }, (_, i) => `string f${i} = ${i + 1};`).join(' ')} }`,
  // An enum of `n` values, used by a message.
  values: (n) => `enum E { ${Array.from({ length: n }, (_, i) => `V${i} = ${i};`).join(' ')} } message M { E e = 1; repeated E es = 2; }`,
  // `n` enum fields, one enum of 50 values: the hints are written for each.
  hints: (n) => `enum E { ${Array.from({ length: 50 }, (_, i) => `VALUE_NUMBER_${i} = ${i};`).join(' ')} } message M { ${Array.from({ length: n }, (_, i) => `E f${i} = ${i + 1};`).join(' ')} }`,
  // `n` statements that each stop the file, one after another.
  junk: (n) => 'message M { string a = 1; }\n'.repeat(n) + 'message',
}
