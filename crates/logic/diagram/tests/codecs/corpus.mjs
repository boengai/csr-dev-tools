// The answers of `main`'s DB Diagram codecs that logic-diagram is held to
// (tests/codecs/main.rs). They are not copied: the script loads `main`'s own
// TypeScript from `src/diagram/codecs/` through Vite and records what it does,
// error text included, over the cases of its specs and seeded random ones. It
// needs the repository's `node_modules` (`pnpm install`) and a checkout of
// `main` (or of any branch that still has `src/diagram/`). Regenerate the
// corpus with Node, from anywhere:
//   node crates/logic/diagram/tests/codecs/corpus.mjs
// It writes one file per codec to `corpus/`:
//   sql.json    `parseSqlDdl`, `generateSql`, `generateCreateTable`,
//               `generateForeignKeys` and `mapColumnType` (codecs/sql.ts)
//   dbml.json   `parseDbml` and `generateDbml` (codecs/dbml.ts)
//   json-schema.json  `parseJsonSchema` (codecs/json-schema.ts), from the text of a schema: its keys
//               stay in the order they were written, where JavaScript puts the whole numbers first
//   typescript.json   `generateTypeScript` (codecs/typescript.ts)
//   mermaid.json      `generateMermaidER` (codecs/mermaid.ts)
// Each part of the crate that adds a codec adds its file to `FILES`.
// A parser's answer is cut to what the Rust types hold, strings are well
// formed (the Rust build reads half an emoji as U+FFFD, ADR-0032 decision 4),
// and where `main` throws the row says so (`threw`).

import fs from 'node:fs'
import path from 'node:path'
import { createServer } from 'vite'

const root = path.resolve(import.meta.dirname, '../../../../..')
const server = await createServer({
  appType: 'custom',
  configFile: false,
  logLevel: 'silent',
  optimizeDeps: { include: [], noDiscovery: true },
  resolve: { alias: { '@': path.join(root, 'src') } },
  root,
  server: { middlewareMode: true },
})
const load = (file) => server.ssrLoadModule(`/src/diagram/${file}`)
const { createSequentialIdMinters } = await load('id-minters.ts')
const sql = await load('codecs/sql.ts')
const dbml = await load('codecs/dbml.ts')
const jsonSchema = await load('codecs/json-schema.ts')
const typescript = await load('codecs/typescript.ts')
const mermaid = await load('codecs/mermaid.ts')

// Seeded, so the corpus is the same on every run.
export const random = (seed) => () => {
  seed = (seed + 0x6d2b79f5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const wellFormed = (value) => {
  if (typeof value === 'string') return value.toWellFormed()
  if (Array.isArray(value)) return value.map(wellFormed)
  if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([k, v]) => [k.toWellFormed(), wellFormed(v)]))
  return value
}
const attempt = (run) => {
  try {
    return wellFormed(run())
  } catch (error) {
    return { threw: `${error?.name}: ${error?.message}` }
  }
}
const normalize = (result) => ({
  errors: result.errors,
  relationships: result.relationships.map((r) => ({
    id: r.id,
    relationType: r.relationType,
    sourceColumnId: r.sourceColumnId,
    sourceTableId: r.sourceTableId,
    targetColumnId: r.targetColumnId,
    targetTableId: r.targetTableId,
  })),
  tables: result.tables.map((t) => ({ columns: t.columns, id: t.id, name: t.name, position: t.position })),
})
const DIALECTS = ['mysql', 'postgresql', 'sqlite']
const rows = (list) => `[\n${list.map((row) => JSON.stringify(row)).join(',\n')}\n]`

// ---- SQL text in ----
const SPEC_SQL = [
  '',
  '   \n ',
  '-- Just a comment\n/* Another comment */',
  'CREATE TABLE users (\n  id INT NOT NULL PRIMARY KEY,\n  name VARCHAR(255),\n  email TEXT NOT NULL,\n  active BOOLEAN\n);',
  'CREATE TABLE users (id INT PRIMARY KEY);\nCREATE TABLE posts (id INT PRIMARY KEY, title VARCHAR(255));\nCREATE TABLE comments (id INT PRIMARY KEY, body TEXT);',
  'CREATE TABLE t (id INT NOT NULL, name TEXT, PRIMARY KEY (id));',
  'CREATE TABLE users (id INT PRIMARY KEY);\nCREATE TABLE posts (id INT PRIMARY KEY, user_id INT NOT NULL, FOREIGN KEY (user_id) REFERENCES users(id));',
  'CREATE TABLE users (id INT PRIMARY KEY);\nCREATE TABLE profiles (id INT PRIMARY KEY, user_id INT NOT NULL UNIQUE, FOREIGN KEY (user_id) REFERENCES users(id));',
  'CREATE TABLE users (id INT PRIMARY KEY);\nCREATE TABLE profiles (id INT PRIMARY KEY, user_id INT NOT NULL, FOREIGN KEY (user_id) REFERENCES users(id), UNIQUE (user_id));',
  'CREATE TABLE users (\n  id INT NOT NULL AUTO_INCREMENT,\n  name VARCHAR(255),\n  PRIMARY KEY (id)\n) ENGINE=InnoDB;',
  'CREATE TABLE users (id SERIAL PRIMARY KEY, name VARCHAR(255));',
  'CREATE TABLE events (id BIGSERIAL PRIMARY KEY);',
  'CREATE TABLE users (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT);',
  '-- This is a comment\nCREATE TABLE users (\n  id INT PRIMARY KEY, -- inline comment\n  name TEXT\n);',
  '/* Multi-line\n   block comment */\nCREATE TABLE users (\n  id INT PRIMARY KEY,\n  name TEXT /* inline block comment */\n);',
  'CREATE TABLE IF NOT EXISTS users (id INT PRIMARY KEY);',
  'CREATE TABLE users (id INT PRIMARY KEY);\nTHIS IS NOT VALID SQL;\nCREATE TABLE posts (id INT PRIMARY KEY);',
  'CREATE TABLE t (active TINYINT(1));',
  'CREATE TABLE t (email VARCHAR(255) UNIQUE);',
  'CREATE TABLE users (id INT PRIMARY KEY);\nCREATE TABLE posts (id INT PRIMARY KEY, user_id INT REFERENCES users(id));',
  "CREATE TABLE t (\n  status VARCHAR(20) DEFAULT 'active',\n  count INT DEFAULT 0\n);",
  'CREATE TABLE "my_table" ("my_col" INT PRIMARY KEY);',
  'CREATE TABLE `users` (`id` INT PRIMARY KEY);',
  'CREATE TABLE a (id INT PRIMARY KEY);\nCREATE TABLE b (id INT PRIMARY KEY);\nCREATE TABLE c (id INT PRIMARY KEY);\nCREATE TABLE d (id INT PRIMARY KEY);',
  'CREATE TABLE t (guid CHAR(36));',
  'CREATE TABLE users (id INT PRIMARY KEY);\nCREATE TABLE posts (id INT PRIMARY KEY, user_id INT, FOREIGN KEY (user_id) REFERENCES users(id));',
  ...['INT', 'INTEGER', 'BIGINT', 'VARCHAR(255)', 'CHAR(50)', 'TEXT', 'MEDIUMTEXT', 'LONGTEXT', 'BOOLEAN', 'BOOL', 'DATE', 'TIMESTAMP', 'DATETIME', 'FLOAT', 'REAL', 'DOUBLE', 'DECIMAL(10,2)', 'NUMERIC(8,3)', 'UUID', 'JSON', 'JSONB', 'BLOB', 'BYTEA', 'BINARY', 'VARBINARY'].map((type) => `CREATE TABLE t (col ${type});`),
]

const pick = (rnd, list) => list[Math.floor(rnd() * list.length)]
const TABLES = ['users', 'users', 'posts', 'posts', 'Users', 'tags', 'a', 'order_items', 'IF', 'ünï', 'x1']
const QUOTE = [(n) => n, (n) => n, (n) => n, (n) => `"${n}"`, (n) => `\`${n}\``, (n) => `'${n}'`]
const COLUMNS = ['id', 'id', 'ID', 'name', 'user_id', 'user_id', 'Id', 'email', 'a', 'b', 'engine_type', 'default_value', 'primary_note', 'unique_id', 'café', 'straße', 'İd', 'x y', '']
const TYPES = [
  'INT', 'INTEGER', 'BIGINT', 'BIGINT(20)', 'BIGSERIAL', 'SERIAL', 'VARCHAR(255)', 'VARCHAR (255)', 'VARCHAR', 'CHAR(50)', 'CHAR(36)', 'CHAR (36)', 'char(36)', 'TEXT', 'MEDIUMTEXT', 'LONGTEXT', 'TINYTEXT',
  'BOOLEAN', 'BOOL', 'TINYINT(1)', 'TINYINT (1)', 'TINYINT', 'DATE', 'DATETIME', 'TIMESTAMP', 'TIMESTAMP WITH TIME ZONE', 'FLOAT', 'REAL', 'DOUBLE', 'DOUBLE PRECISION', 'DECIMAL(10,2)', 'DECIMAL(10, 2)',
  'DECIMAL (10, 2)', 'NUMERIC(8,3)', 'UUID', 'JSON', 'JSONB', 'BLOB', 'BYTEA', 'BINARY', 'VARBINARY(16)', 'INTERVAL', "ENUM('a','b')", 'int unsigned', 'varchar(255) character set utf8', 'foo_type', 'int(11)', 'Int', 'varchar', 'DECIMAL(10', 'VARCHAR (', 'VARCHAR ()', 'VARCHAR(2', ')',
]
const MODIFIERS = ['', '', '', 'NOT NULL', 'NULL', 'PRIMARY KEY', 'UNIQUE', 'AUTO_INCREMENT', 'AUTOINCREMENT', "DEFAULT 'x'", 'DEFAULT 0', 'DEFAULT NULL', 'REFERENCES users(id)', 'REFERENCES "users" (id)', 'references Users (ID)', 'REFERENCES users', 'REFERENCES (id)', 'CHECK (a > 0)', "COMMENT 'primary'", 'PRIMARY', 'not   null', 'NOT\nNULL', 'unique key', 'NOT NULL UNIQUE', 'PRIMARY KEY AUTOINCREMENT', 'REFERENCES users(id) ON DELETE CASCADE', 'REFERENCES  `users`  ( `id` )']
const TABLE_LEVEL = [
  'PRIMARY KEY (id)', 'PRIMARY KEY (a, b)', 'PRIMARY KEY ("id")', 'PRIMARY KEY(`id`)', 'primary key (ID)', 'PRIMARY  KEY  ( id )', 'UNIQUE (email)', 'UNIQUE KEY idx (email)', 'UNIQUE(email)', 'unique (Name)',
  'FOREIGN KEY (user_id) REFERENCES users(id)', 'FOREIGN KEY (user_id) REFERENCES users(id)', 'FOREIGN KEY (user_id) REFERENCES users(id)', 'UNIQUE (user_id)', 'foreign key (`user_id`) references `users` (`id`)', 'FOREIGN KEY ( user_id ) REFERENCES users ( id )', 'FOREIGN KEY (user_id) REFERENCES "Users"("ID")', 'FOREIGN KEY (id) REFERENCES x1(id)',
  'FOREIGN KEY (a) REFERENCES', 'FOREIGN KEY () REFERENCES t(id)', 'FOREIGN KEY ( ) REFERENCES t(id)', 'PRIMARY KEY ()', 'PRIMARY KEY ( )', 'UNIQUE ( )', 'PRIMARY KEY ("")', 'FOREIGN KEY (a) REFERENCES t ()',
  'CONSTRAINT fk_x FOREIGN KEY (user_id) REFERENCES users(id)', 'constraint pk primary key (id)', 'CONSTRAINT u UNIQUE (email)', 'CONSTRAINT chk CHECK (a>0)', 'CONSTRAINT a CONSTRAINT b PRIMARY KEY (id)',
  'KEY idx (a)', 'INDEX (a)', 'ENGINE=InnoDB', 'DEFAULT CHARSET=utf8', 'engine', '',
]
const OTHERS = ['ALTER TABLE x ADD COLUMN y INT', "INSERT INTO users VALUES (1, 'a')", 'DROP TABLE x', 'CREATE INDEX i ON users(id)', 'SELECT 1', 'CREATE TABLE', 'CREATE TABLE (a INT)', 'CREATE TABLE x', 'CREATE TABLE x (', 'CREATE TABLE x )', 'CREATE TABLE x ) (', 'CREATE VIEW v AS SELECT 1', 'create table', 'CREATE TEMP TABLE tmp (a INT)', 'garbage ' + 'long '.repeat(20) + 'text', 'é'.repeat(30) + '😀'.repeat(31), 'x'.repeat(59) + '😀' + 'tail']
const COMMENTS = ['-- note\n', '/* note */', '-- a; b\n', '/* a; b */', '/* open', '--', '/**/', '-- c\r\n', '/*/']
const SPACES = [' ', ' ', '\n', '\t', '\r\n', ' ', '　', '﻿', '\u0085', ' ', '  ']
const NOISE = ['(', ')', ',', ';', "'", '"', '`', '-', '--', '/*', '*/', '\n', ' ', 'ß', 'ı', 'İ', 'ſ', 'é', ' ', '\u0085']

const columnDef = (rnd) => {
  const quote = pick(rnd, QUOTE)
  const name = quote(pick(rnd, COLUMNS))
  return `${name}${pick(rnd, SPACES)}${pick(rnd, TYPES)}${rnd() < 0.5 ? '' : ' ' + pick(rnd, MODIFIERS)}${rnd() < 0.1 ? ' ' + pick(rnd, MODIFIERS) : ''}`
}
const body = (rnd) => {
  const defs = []
  for (let i = Math.floor(rnd() * 5); i >= 0; i--) defs.push(columnDef(rnd))
  for (let i = Math.floor(rnd() * 3); i > 0 && rnd() < 0.7; i--) defs.splice(Math.floor(rnd() * (defs.length + 1)), 0, pick(rnd, TABLE_LEVEL))
  return defs.join(pick(rnd, [',', ',\n  ', ' , ', ', ']))
}
const statement = (rnd) => {
  if (rnd() < 0.12) return pick(rnd, OTHERS)
  const name = pick(rnd, QUOTE)(pick(rnd, TABLES))
  const head = pick(rnd, ['CREATE TABLE', 'create table', 'CREATE TABLE IF NOT EXISTS', 'create table if not exists', 'CREATE  TABLE', 'CREATE\nTABLE', 'CREATE TABLE IF NOT  EXISTS'])
  const tail = pick(rnd, ['', '', '', ' ENGINE=InnoDB DEFAULT CHARSET=utf8mb4', ' ENGINE=InnoDB', ' WITHOUT ROWID'])
  return `${head}${pick(rnd, [' ', ' ', '\n'])}${name}${pick(rnd, [' ', '', '\n'])}(${pick(rnd, ['', '\n  ', ' '])}${body(rnd)}${pick(rnd, ['', '\n', ' '])})${tail}`
}
const script = (rnd) => {
  let text = ''
  for (let i = Math.floor(rnd() * 4); i >= 0; i--) {
    if (rnd() < 0.2) text += pick(rnd, COMMENTS)
    text += statement(rnd) + pick(rnd, [';', ';', ';\n', ';\n\n', ' ;', ''])
    if (rnd() < 0.15) text += pick(rnd, COMMENTS)
  }
  return text
}
const mutate = (rnd, text) => {
  const chars = [...text]
  for (let i = 1 + Math.floor(rnd() * 3); i > 0; i--) {
    const at = Math.floor(rnd() * (chars.length + 1))
    const kind = rnd()
    if (kind < 0.35) chars.splice(at, 1)
    else if (kind < 0.7) chars.splice(at, 0, pick(rnd, NOISE))
    else if (kind < 0.85) chars.splice(at, 1, pick(rnd, NOISE))
    else chars.splice(at, 0, ...chars.slice(at, at + 1 + Math.floor(rnd() * 8)))
  }
  return chars.join('')
}

const parseRows = []
const recordParse = (text, dialect) =>
  parseRows.push({ dialect, out: attempt(() => normalize(sql.parseSqlDdl(text, dialect, createSequentialIdMinters()))), sql: text })
for (const text of SPEC_SQL) for (const dialect of DIALECTS) recordParse(text, dialect)
// Where `main` reads past `CONSTRAINT` again and again, and the stack is full: a definition that starts with it and has no
// name and a space after it. The Rust build reads these as columns (differences.rs).
const CONSTRAINT_LOOPS = ['CONSTRAINT', 'CONSTRAINT pk', 'CONSTRAINTS int', 'constraint_name TEXT', 'constraint\tpk', 'constraınt x']
for (const text of CONSTRAINT_LOOPS) recordParse(`CREATE TABLE t (id INT, ${text});`, 'postgresql')
{
  const rnd = random(245)
  for (let i = 0; i < 520; i++) {
    const text = script(rnd)
    recordParse(text, pick(rnd, DIALECTS))
    if (i % 2 === 0) recordParse(mutate(rnd, text), pick(rnd, DIALECTS))
  }
}

// ---- SQL text out ----
const flags = (rnd) => ({ isForeignKey: rnd() < 0.3, isNullable: rnd() < 0.5, isPrimaryKey: rnd() < 0.3, isUnique: rnd() < 0.3 })
const COLUMN_TYPES = ['BIGINT', 'BLOB', 'BOOLEAN', 'DATE', 'DECIMAL', 'FLOAT', 'INT', 'JSON', 'SERIAL', 'TEXT', 'TIMESTAMP', 'UUID', 'VARCHAR']
const KINDS = ['1:1', '1:N', '1:N', 'N:M', 'N:M', 'weird']
const NAMES_OUT = ['users', 'posts', 'tags', 'a b', 'Order', 'ü', 'x ', ' y', 'x);', 'cols']
const schemaOf = (rnd, shape = {}) => {
  const tables = []
  const count = shape.tables ?? Math.floor(rnd() * 5)
  for (let t = 0; t < count; t++) {
    const columns = []
    for (let c = Math.floor(rnd() * 5); c > 0; c--) {
      columns.push({
        constraints: flags(rnd),
        id: `c${t}_${columns.length % (shape.idMod ?? 99)}`,
        name: rnd() < (shape.plain ?? 0.8) ? ['id', 'user_id', 'name', 'email', 'a', 'b'][columns.length % 6] : pick(rnd, shape.names ?? NAMES_OUT),
        type: rnd() < 0.92 ? pick(rnd, COLUMN_TYPES) : pick(rnd, shape.weird ?? ['FOO', 'CHAR', 'toString', 'int ']),
      })
    }
    tables.push({ columns, id: rnd() < 0.05 && t > 0 ? 't0' : `t${t}`, name: rnd() < (shape.plain ?? 0.8) ? ['users', 'posts', 'tags', 'items', 'logs'][t % 5] : pick(rnd, shape.names ?? NAMES_OUT), position: { x: t * 600, y: 0 } })
  }
  const relationships = []
  for (let r = Math.floor(rnd() * 5); r > 0; r--) {
    const some = () => (tables.length && rnd() < 0.9 ? pick(rnd, tables) : { id: 'gone', columns: [] })
    const source = some()
    const target = some()
    const column = (table) => (table.columns.length && rnd() < 0.9 ? pick(rnd, table.columns).id : 'no-column')
    relationships.push({ id: `r${r}`, relationType: pick(rnd, shape.kinds ?? KINDS), sourceColumnId: column(source), sourceTableId: source.id, targetColumnId: column(target), targetTableId: target.id })
  }
  return { relationships, tables }
}
const generateRows = []
const recordGenerate = (schema) =>
  generateRows.push({
    create: Object.fromEntries(DIALECTS.map((d) => [d, schema.tables.map((t) => sql.generateCreateTable(t, d))])),
    keys: Object.fromEntries(DIALECTS.map((d) => [d, sql.generateForeignKeys(schema.relationships, schema.tables, d)])),
    schema,
    sql: Object.fromEntries(DIALECTS.map((d) => [d, attempt(() => sql.generateSql(schema, d))])),
  })
{
  const rnd = random(2450)
  const column = (id, name, type, constraints = {}) => ({ constraints: { isForeignKey: false, isNullable: true, isPrimaryKey: false, isUnique: false, ...constraints }, id, name, type })
  const table = (id, name, columns) => ({ columns, id, name, position: { x: 0, y: 0 } })
  const key = { isNullable: false, isPrimaryKey: true, isUnique: true }
  const rel = (id, relationType, sourceTableId, sourceColumnId, targetTableId, targetColumnId) => ({ id, relationType, sourceColumnId, sourceTableId, targetColumnId, targetTableId })
  recordGenerate({ relationships: [], tables: [] })
  recordGenerate({ relationships: [], tables: [table('t1', 'empty_table', [])] })
  recordGenerate({ relationships: [rel('r1', '1:N', 't1', 'c1', 't2', 'c2')], tables: [table('t1', 'a', []), table('t2', 'b', [column('c2', 'x', 'INT')])] })
  recordGenerate({
    relationships: [rel('r1', '1:N', 't1', 'c1', 't2', 'c3')],
    tables: [table('t2', 'posts', [column('c2', 'id', 'SERIAL', key), column('c3', 'user_id', 'INT', { isForeignKey: true })]), table('t1', 'users', [column('c1', 'id', 'SERIAL', key)])],
  })
  recordGenerate({
    relationships: [rel('r1', 'N:M', 't1', 'c1', 't2', 'c2')],
    tables: [table('t1', 'students', [column('c1', 'id', 'SERIAL', key)]), table('t2', 'courses', [column('c2', 'id', 'SERIAL', key)])],
  })
  recordGenerate({
    relationships: [rel('r1', '1:N', 't1', 'c1', 't1', 'c2'), rel('r2', '1:N', 't2', 'c3', 't1', 'c2')],
    tables: [table('t1', 'nodes', [column('c1', 'id', 'INT', key), column('c2', 'parent_id', 'INT')]), table('t2', 'edges', [column('c3', 'id', 'UUID', key)])],
  })
  for (let i = 0; i < 200; i++) recordGenerate(schemaOf(rnd))
  for (let i = 0; i < 30; i++) recordGenerate(schemaOf(rnd, { tables: 3 + Math.floor(rnd() * 3) }))
}
const typeRows = []
for (const type of [...COLUMN_TYPES, 'CHAR', 'toString', '__proto__', 'constructor', 'hasOwnProperty', '', 'int']) for (const dialect of DIALECTS) typeRows.push({ dialect, out: sql.mapColumnType(type, dialect), type })

// ---- DBML ----
const SPEC_DBML = [
  '',
  'Table users {\n  id serial [pk]\n  name varchar [not null]\n  bio text [null]\n}',
  'Table users {\n  email varchar [unique]\n}',
  'Table users {\n  id int [pk]\n}\n\nTable posts {\n  id int [pk]\n  user_id int [not null]\n}\n\nRef: users.id < posts.user_id',
  'Table users {\n  id int [pk]\n}\n\nTable profiles {\n  user_id int [pk]\n}\n\nRef: users.id - profiles.user_id',
  'Table tags {\n  id int [pk]\n}\n\nTable posts {\n  id int [pk]\n}\n\nRef: tags.id <> posts.id',
  'Table users {\n  id int [pk]\n}\n\nTable posts {\n  user_id int [not null]\n}\n\nRef: posts.user_id > users.id',
  'Table users {\n  id int [pk]\n  name varchar',
  'Table users {\n  id serial [pk]\n  data unknowntype\n}',
  'Ref: broken syntax',
  '// This is a comment\nTable users {\n  id int [pk]\n  // Another comment\n  name varchar\n}',
  'Table a {\n  id int [pk]\n}\n\nTable b {\n  id int [pk]\n}\n\nTable c {\n  id int [pk]\n}\n\nTable d {\n  id int [pk]\n}',
  'Table users {\n  id int [pk]\n}\n\nTable posts {\n  id int [pk]\n  user_id int [ref: > users.id]\n}',
  'Table users\n{\n  id int [pk]\n}',
  'Table users\n  id int\n}\nTable b {\n}',
  'Table a {\n  x int\nTable b {\n  y int\n}',
  '  \n\n',
  'Table t {\n  [a b]\n  a int [] [pk]\n  x int [null, not null]\n  y int [not null, null]\n  z [pk] int [unique]\n}',
]
const D_TABLES = ['users', 'users', 'posts', 'Users', 'tags', 'a', 'x1']
const D_HEAD = ['Table {name} {', 'table {name}{', 'Table {name}', 'TABLE  {name}  {  ', 'Table {name} {}', 'Table {name} {{', 'Table "{name}" {', 'Table {name} extra {', 'Table  {name}\t{']
const D_COLUMNS = [
  'id serial [pk]', 'id int [pk]', 'name varchar [not null]', 'bio text [null]', 'email varchar [unique]', 'user_id int [ref: > users.id]', 'user_id int [ref: - Users.ID]', 'z int [pk, not null, unique]',
  'a int [primary key]', 'b int []', 'c int [ ]', 'd int [increment]', "e int [note: 'x']", 'f varchar(255)', 'h', 'i int [pk', 'j int pk]', 'k int [pk] [unique]', 'l [pk]', 'm int [ref: > users.id, unique]',
  'n int [ref:>users.id]', 'o int [REF: < Users.Id]', 'p int [ref: users.id]', 'q int [ref: > .id]', '"name" int', '{', '}', 'r int extra [pk]', 's Integer', 't JSONB', 'u BOOL', 'v unknowntype', 'w date [null, unique]',
  'x int [ pk , NOT NULL ]', 'y int [[pk]', 'a int [x] [pk]', 'b  uuid   [pk]  ', 'c timestamp [ref: > users.id, ref: > posts.id]', 'd float [ref: >> users.id]', 'e decimal [ref: > users.]', 'f blob [pk]]', 'g bigint[pk]',
  'name int [note: "a]b"]', 'x int\t[null]', 'k int [not null]  ', 'a [b] int', 'n int', 'é int',
]
const D_REFS = ['Ref: users.id < posts.user_id', 'ref : a.b > c.d', 'Ref: users.id - posts.id', 'Ref: tags.id <> posts.id', 'Ref:users.id<posts.user_id', 'Ref: broken syntax', 'Ref: a.b < c', 'Ref: x.y < z.w', 'Ref: users.zzz < posts.id', 'Ref name: a.b < c.d', 'Ref: posts.user_id > users.id', 'REF: Users.ID < Posts.USER_ID', 'Ref: users.id <> <> posts.id', 'Ref: users.id >< posts.id', 'Ref:', 'Ref']
const D_OTHER = ['Enum x {', 'Project p {', 'garbage', '// c', '-- c', '/* c */', 'Note: hi', 'Table', 'Table {', '}', '{', '']
const dbmlBlock = (rnd) => {
  const name = pick(rnd, D_TABLES)
  const lines = [pick(rnd, D_HEAD).replaceAll('{name}', name)]
  if (rnd() < 0.1) lines.push('{')
  for (let i = Math.floor(rnd() * 5); i > 0; i--) lines.push(pick(rnd, SPACES.slice(0, 2)).trim() + (rnd() < 0.15 ? '  ' : '') + pick(rnd, D_COLUMNS))
  if (rnd() < 0.9) lines.push('}')
  return lines.join(pick(rnd, ['\n', '\n', '\n', '\r\n']))
}
const dbmlScript = (rnd) => {
  const parts = []
  for (let i = Math.floor(rnd() * 4); i >= 0; i--) {
    parts.push(rnd() < 0.8 ? dbmlBlock(rnd) : pick(rnd, D_OTHER))
    if (rnd() < 0.4) parts.push(pick(rnd, D_REFS))
  }
  return parts.join(pick(rnd, ['\n', '\n\n', '\n']))
}
const dbmlNoise = (rnd, text) => {
  const chars = [...text]
  for (let i = 1 + Math.floor(rnd() * 3); i > 0; i--) {
    const at = Math.floor(rnd() * (chars.length + 1))
    const kind = rnd()
    const noise = pick(rnd, ['[', ']', '.', '<', '>', '-', ':', '{', '}', ',', ' ', '\n', '\t', ' ', ' ', 'ß', 'İ', '/', 'é'])
    if (kind < 0.35) chars.splice(at, 1)
    else if (kind < 0.7) chars.splice(at, 0, noise)
    else if (kind < 0.85) chars.splice(at, 1, noise)
    else chars.splice(at, 0, ...chars.slice(at, at + 1 + Math.floor(rnd() * 8)))
  }
  return chars.join('')
}
// A script whose tables and references mostly agree, so that relations are made.
const dbmlLinked = (rnd) => {
  const names = ['users', 'posts', 'tags', 'Users'].slice(0, 2 + Math.floor(rnd() * 3))
  const columnNames = ['id', 'user_id', 'tag_id', 'Id']
  const blocks = names.map((name) => {
    const lines = [`Table ${name} {`]
    for (const column of columnNames.filter((c, i) => i === 0 || rnd() < 0.6)) {
      const reference = rnd() < 0.3 ? `ref: ${pick(rnd, ['>', '-', '<', '>'])} ${pick(rnd, names)}.${pick(rnd, columnNames)}` : ''
      const tags = [pick(rnd, ['pk', 'unique', 'null', 'not null', '']), reference].filter(Boolean).join(', ')
      lines.push(`  ${column} ${pick(rnd, ['int', 'serial', 'varchar', 'uuid'])}${tags ? ` [${tags}]` : ''}`)
    }
    lines.push('}')
    return lines.join('\n')
  })
  for (let i = Math.floor(rnd() * 4); i > 0; i--) blocks.push(`Ref: ${pick(rnd, names)}.${pick(rnd, columnNames)} ${pick(rnd, ['<', '>', '-', '<>'])} ${pick(rnd, [...names, 'ghost'])}.${pick(rnd, [...columnNames, 'nope'])}`)
  return blocks.join('\n\n')
}
const dbmlParseRows = []
const recordDbml = (text) => dbmlParseRows.push({ dbml: text, out: attempt(() => normalize(dbml.parseDbml(text, createSequentialIdMinters()))) })
for (const text of SPEC_DBML) recordDbml(text)
{
  const rnd = random(2451)
  for (let i = 0; i < 560; i++) {
    const text = dbmlScript(rnd)
    recordDbml(text)
    if (i % 2 === 0) recordDbml(dbmlNoise(rnd, text))
  }
  for (let i = 0; i < 160; i++) {
    const text = dbmlLinked(rnd)
    recordDbml(text)
    if (i % 4 === 0) recordDbml(dbmlNoise(rnd, text))
  }
}
const dbmlGenerateRows = []
{
  const rnd = random(2452)
  const shape = () => ({ idMod: rnd() < 0.3 ? 3 : 99, kinds: ['1:1', '1:N', '1:N', 'N:M', 'weird', 'mixed Case'], names: [...NAMES_OUT, '', ' '], weird: ['FOO', 'CHAR', 'int ', 'Mixed Case', ''] })
  const schemas = [{ relationships: [], tables: [] }]
  for (let i = 0; i < 220; i++) schemas.push(schemaOf(rnd, shape()))
  for (let i = 0; i < 30; i++) schemas.push(schemaOf(rnd, { ...shape(), tables: 3 + Math.floor(rnd() * 3) }))
  for (const schema of schemas) dbmlGenerateRows.push({ out: attempt(() => dbml.generateDbml(schema)), schema })
}
// What `main` makes of a name that is a property of `Object.prototype`, which its maps are plain objects of: the Rust build reads
// them as types and kinds it does not know (differences.rs).
const PROTOTYPE_NAMES = ['constructor', 'hasOwnProperty', 'isPrototypeOf', 'propertyIsEnumerable', 'toLocaleString', 'toString', 'valueOf', '__proto__']
const dbmlPrototypeRows = PROTOTYPE_NAMES.map((name) => {
  const column = { constraints: { isForeignKey: false, isNullable: true, isPrimaryKey: false, isUnique: false }, id: 'c', name: 'c', type: name }
  const table = (id) => ({ columns: [column], id, name: id, position: { x: 0, y: 0 } })
  const relationship = { id: 'r', relationType: name, sourceColumnId: 'c', sourceTableId: 'a', targetColumnId: 'c', targetTableId: 'b' }
  const reads = ['constructor', '__proto__'].includes(name) ? attempt(() => normalize(dbml.parseDbml(`Table t {\n  c ${name}\n}`, createSequentialIdMinters()))) : null
  const out = attempt(() => dbml.generateDbml({ relationships: [relationship], tables: [table('a'), table('b')] }))
  return { name, out, reads: reads && { errors: reads.errors, types: reads.tables.map((t) => t.columns.map((c) => c.type ?? null)) } }
})

// ---- TypeScript and Mermaid out ----
const WORDS = ['user_profile', 'USER-NAME', '  lead', 'a_b_c', 'x__y', 'ßeta', '😀face', 'İstanbul', 'Σίσυφος ΣΑΣ', 'a b', 'a\tb', 'a\n\nb', '_a_b', '__', '-', '_', '', ' ', 'é_ü', 'user_Id', 'a_é', 'a_1', 'a_B', '__a', 'my-table_name x', 'ǆ_ǆ', 'ﬁne_print', 'x\u0085y', 'x﻿y', 'x y', 'x　y', 'a_b-', 'Ünï cødé']
const exportSchemas = (seed, count, extra = {}) => {
  const rnd = random(seed)
  const shape = () => ({ idMod: rnd() < 0.3 ? 3 : 99, kinds: ['1:1', '1:N', '1:N', 'N:M', 'weird', 'mixed Case', ''], names: WORDS, plain: 0.3, weird: ['FOO', 'CHAR', 'int ', 'Mixed Case', '', 'ß'], ...extra })
  const schemas = [{ relationships: [], tables: [] }]
  for (let i = 0; i < count; i++) schemas.push(schemaOf(rnd, shape()))
  for (let i = 0; i < count / 8; i++) schemas.push(schemaOf(rnd, { ...shape(), tables: 3 + Math.floor(rnd() * 3) }))
  return schemas
}
const exportRows = (write) => exportSchemas(2453, 240).map((schema) => ({ out: attempt(() => write(schema)), schema }))
const typescriptRows = exportRows(typescript.generateTypeScript)
const mermaidRows = exportRows(mermaid.generateMermaidER)
const prototypeSchema = (name) => {
  const column = { constraints: { isForeignKey: false, isNullable: true, isPrimaryKey: false, isUnique: false }, id: 'c', name: 'c', type: name }
  const table = (id) => ({ columns: [column], id, name: id, position: { x: 0, y: 0 } })
  const relationship = { id: 'r', relationType: name, sourceColumnId: 'c', sourceTableId: 'a', targetColumnId: 'c', targetTableId: 'b' }
  return { relationships: [relationship], tables: [table('a'), table('b')] }
}
const prototypeRows = (write) => PROTOTYPE_NAMES.map((name) => ({ name, out: attempt(() => write(prototypeSchema(name))) }))

// ---- JSON Schema in ----
const text = JSON.stringify
const object = (pairs) => `{${pairs.map(([key, value]) => `${text(key)}:${value}`).join(',')}}`
const J_NAMES = ['User', 'Post', 'Tag', 'user_account', 'x y', '', '2', '10', '1', '0', '01', '4294967294', '4294967295', '-1', '1.5', '__proto__', 'ünï']
const J_PROPS = ['id', 'id', 'user_id', 'name', 'owner', 'author', 'Id', 'tags', '0', '1', '2', '10', '__proto__', 'é']
const J_TYPES = ['string', 'string', 'integer', 'number', 'boolean', 'array', 'object', 'null', '', 'String', 'INTEGER', ' string', 'any', 'str\u0000ing']
const J_TYPE_VALUES = [...J_TYPES.map(text), '5', '0', 'true', 'false', 'null', '["string"]', '["array","x"]', '[]', '[null]', '[["integer"]]', '{}', '{"a":1}', '[{}]', '[1,2]', '[1.5e21]', '[true,"x"]', '{"toString":1}', '[{"toString":null}]', '{"valueOf":1,"toString":"a"}', '[[],[]]']
const J_REFS = ['#/definitions/User', '#/definitions/User', '#/$defs/Post', '#/$defs/User', '#/definitions/Post', '#/definitions/', '#/definitions/x\ny', '#/definitions/Nope', 'definitions/User', '#/definitions/User/extra', 'foo#/$defs/User', '', 'a #/definitions/\n#/definitions/User', '#/definitions/ User', '#/definitions/\nUser', '#/defs/User', '#/definitions/x y', '#/$defs/ünï', '#/definitions/2', '#/definitions/__proto__', '#/definitions/#/definitions/User', '##/definitions/Tag', '#/definitions/Tag\r']
const J_REF_VALUES = [...J_REFS.map(text), '5', 'true', '{}', '[]', 'null', '0', 'false', '["#/definitions/User"]']
const J_REQUIRED = ['[]', '["id"]', '["id","name"]', '["name"]', '["user_id","owner"]', '[1,"id",null]', '"id"', '"name"', '""', 'null', '5', '0', 'true', 'false', '{}', '{"a":1}', '["__proto__"]', '[["id"]]', '"ab😀"']
const prop = (rnd) => {
  const r = rnd()
  if (r < 0.06) return pick(rnd, ['null', '5', '"x"', 'true', 'false', '0', '""'])
  if (r < 0.1) return pick(rnd, ['[]', '[1]', '{}', '["type"]', '[{"type":"string"}]'])
  const pairs = []
  if (rnd() < 0.7) pairs.push(['type', rnd() < 0.8 ? text(pick(rnd, J_TYPES.slice(0, 8))) : pick(rnd, J_TYPE_VALUES)])
  if (rnd() < 0.35) pairs.push(['$ref', rnd() < 0.93 ? text(pick(rnd, J_REFS)) : pick(rnd, J_REF_VALUES)])
  if (rnd() < 0.1) pairs.push(['description', '"d"'])
  if (rnd() < 0.1) pairs.push(['type', pick(rnd, J_TYPE_VALUES)])
  return object(pairs)
}
const properties = (rnd) => {
  const r = rnd()
  if (r < 0.04) return pick(rnd, ['null', '5', '"id"', 'true', 'false', '0', '""', '[]', '{}'])
  if (r < 0.08) return `[${Array.from({ length: Math.floor(rnd() * 3) }, () => prop(rnd)).join(',')}]`
  const pairs = []
  for (let i = Math.floor(rnd() * 5); i >= 0; i--) pairs.push([pick(rnd, J_PROPS), prop(rnd)])
  return object(pairs)
}
const definition = (rnd) => {
  const r = rnd()
  if (r < 0.06) return pick(rnd, ['null', '5', '"s"', 'true', 'false', '0', '""'])
  if (r < 0.1) return pick(rnd, ['[]', '[1]', '[{"properties":{"a":{}}}]', '{}'])
  const pairs = [['type', '"object"']]
  if (rnd() < 0.9) pairs.push(['properties', properties(rnd)])
  if (rnd() < 0.5) pairs.push(['required', rnd() < 0.9 ? pick(rnd, J_REQUIRED.slice(0, 9)) : pick(rnd, J_REQUIRED)])
  return object(pairs)
}
const definitions = (rnd) => {
  const r = rnd()
  if (r < 0.03) return pick(rnd, ['null', '5', '"defs"', 'true', 'false', '0', '""', '[]', '{}'])
  if (r < 0.1) return `[${Array.from({ length: Math.floor(rnd() * 3) }, () => definition(rnd)).join(',')}]`
  const pairs = []
  for (let i = Math.floor(rnd() * 4) + 1; i > 0; i--) pairs.push([pick(rnd, J_NAMES), definition(rnd)])
  return object(pairs)
}
const schemaText = (rnd) => {
  const r = rnd()
  if (r < 0.04) return pick(rnd, ['null', '5', '"x"', 'true', '[]', '{}', '[{"definitions":{}}]', '0'])
  const key = rnd() < 0.6 ? 'definitions' : '$defs'
  const pairs = [[key, definitions(rnd)]]
  if (rnd() < 0.12) pairs.push([key === 'definitions' ? '$defs' : 'definitions', definitions(rnd)])
  if (rnd() < 0.1) pairs.unshift(['definitions', pick(rnd, ['null', 'false', '0', '""'])])
  return object(pairs)
}
// A schema whose references mostly agree with its definitions, so that relations are made.
const linkedRoot = (rnd) => {
  const names = ['User', 'Post', 'Tag', 'Comment'].slice(0, 2 + Math.floor(rnd() * 3))
  const pairs = names.map((name) => {
    const props = [[rnd() < 0.7 ? 'id' : 'key', '{"type":"integer"}']]
    for (let i = Math.floor(rnd() * 3); i > 0; i--) props.push([pick(rnd, ['owner', 'parent', 'tag_id', 'author']), object([['$ref', text(`#/${pick(rnd, ['definitions', '$defs'])}/${pick(rnd, [...names, 'Ghost'])}`)]])])
    return [name, object([['properties', object(props)], ['required', pick(rnd, ['["id"]', '["owner"]', '[]'])]])]
  })
  return object([[rnd() < 0.5 ? 'definitions' : '$defs', object(pairs)]])
}
const SPEC_JSON = [
  'null', '5', '"x"', '[]', '{}', '{"definitions":{}}', '{"$defs":{}}', '{"definitions":null,"$defs":{"A":{"properties":{"id":{"type":"integer"}}}}}', '{"definitions":"nope"}', '{"definitions":[]}',
  '{"definitions":{"User":{"type":"object","properties":{"id":{"type":"integer"},"name":{"type":"string"},"email":{"type":"string"}},"required":["name"]}}}',
  '{"definitions":{"A":{"properties":{"x":{"type":"string"}}},"B":"not an object","C":null,"D":{"properties":{"y":{"type":"integer"}}}}}',
  '{"definitions":{"User":{"properties":{"id":{"type":"integer"}}},"Post":{"properties":{"id":{"type":"integer"},"author":{"$ref":"#/definitions/User"}}}}}',
  '{"$defs":{"User":{"properties":{"id":{"type":"integer"}}},"Post":{"properties":{"id":{"type":"integer"},"author":{"$ref":"#/$defs/User"}}}}}',
  '{"definitions":{"A":{"properties":{"x":{"$ref":"#/definitions/Missing"}}}}}',
  '{"definitions":{"A":{"properties":{"flags":{"type":"array"},"meta":{"type":"object"},"n":{"type":"number"},"b":{"type":"boolean"},"z":{"type":"null"}}}}}',
  '{"definitions":{"A":{"properties":{"ok":{"type":"string"},"bad":null,"worse":"x"}}}}',
  '{"definitions":{"10":{"properties":{"id":{}}},"2":{"properties":{"id":{}}},"a":{"properties":{"id":{}}},"1":{"properties":{"id":{}}}}}',
  '{"definitions":{"A":{"properties":{"x":{"type":"string"}},"required":5}}}',
  '{"definitions":{"A":{"properties":{"x":{"$ref":5}}}}}',
]
const jsonParseRows = []
const recordJson = (input) => jsonParseRows.push({ out: attempt(() => normalize(jsonSchema.parseJsonSchema(JSON.parse(input), createSequentialIdMinters()))), text: input })
for (const input of SPEC_JSON) recordJson(input)
{
  const rnd = random(2454)
  for (let i = 0; i < 520; i++) recordJson(schemaText(rnd))
  for (let i = 0; i < 160; i++) recordJson(linkedRoot(rnd))
}
// A type named like a property of `Object.prototype` (differences.rs): `main` reads it from a plain object.
const jsonPrototypeRows = PROTOTYPE_NAMES.map((name) => {
  const out = jsonSchema.parseJsonSchema(JSON.parse(`{"definitions":{"A":{"properties":{"p":{"type":${text(name)}}}}}}`), createSequentialIdMinters())
  return { name, types: out.tables.map((t) => t.columns.map((c) => (typeof c.type === 'string' ? c.type : typeof c.type))) }
})

await server.close()
const FILES = {
  'dbml.json': { generate: rows(dbmlGenerateRows), parse: rows(dbmlParseRows), prototypes: rows(dbmlPrototypeRows) },
  'json-schema.json': { parse: rows(jsonParseRows), prototypes: rows(jsonPrototypeRows) },
  'mermaid.json': { generate: rows(mermaidRows), prototypes: rows(prototypeRows(mermaid.generateMermaidER)) },
  'sql.json': { generate: rows(generateRows), parse: rows(parseRows), types: rows(typeRows) },
  'typescript.json': { generate: rows(typescriptRows), prototypes: rows(prototypeRows(typescript.generateTypeScript)) },
}
const dir = path.join(import.meta.dirname, 'corpus')
fs.mkdirSync(dir, { recursive: true })
for (const [file, sections] of Object.entries(FILES)) {
  const text = `{\n${Object.entries(sections).map(([key, value]) => `"${key}": ${value}`).join(',\n')}\n}\n`
  fs.writeFileSync(path.join(dir, file), text)
}
