// The answers of `main`'s SQL Formatter that tool-sql-formatter is held to
// (src/tests/javascript.rs). `main` runs no SQL of its own here: `SqlFormatter.tsx` calls
// `formatSql(source, dialect, indent)` (src/wasm/formatter.ts), which returns '' for a source
// that is blank to JavaScript's `trim` and otherwise asks the `formatter` wasm package
// (`format_sql(source, dialect, indent)`). So this loads that package as
// `wasm-pack build wasm/crates/formatter --target nodejs` makes it from `main`, and asks it what
// the wrapper asks, for every source under what the Tool's two selects can hold: the five dialects
// and the indents 2 and 4. A seventh of the sources are also asked for an indent the selects do
// not list (0, 1, 3 or 8), which a saved value can hold. Regenerate the corpus with Node, from a
// checkout of `main`:
//   wasm-pack build wasm/crates/formatter --target nodejs --out-dir /tmp/pkg-formatter
//   node crates/tools/sql-formatter/tests/javascript/corpus.mjs /tmp/pkg-formatter \
//     > crates/tools/sql-formatter/tests/javascript/corpus.json
// Each case keeps the answers for the standard dialect with 2 and with 4 spaces, and whether
// `main` answered the same for the other four dialects (`agree`: it reads none). `huge` holds the
// sources too long to keep: each is `unit` written `times` over, with the length and the FNV-1a
// hash (64 bits, of the UTF-8 bytes) of what `main` answered.
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const require = createRequire(import.meta.url)
const wasm = require(resolve(process.argv[2], 'formatter.js'))

const DIALECTS = ['sql', 'postgresql', 'mysql', 'sqlite', 'bigquery']
const OTHER_INDENTS = [0, 1, 3, 8]

const isEmpty = (input) => input.trim().length === 0
const format = (source, dialect, indent) => (isEmpty(source) ? '' : wasm.format_sql(source, dialect, indent))

// A small deterministic generator, so the corpus is the same on every run.
const mulberry32 = (seed) => () => {
  seed = (seed + 0x6d2b79f5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const rand = mulberry32(118)
const below = (n) => Math.floor(rand() * n)
const pick = (list) => list[below(list.length)]

// The cases of `src/wasm/formatter.spec.ts` and of the journeys (`e2e/code-tools-extended.spec.ts`).
const SPEC = [
  'select id, name from users where id = 1',
  'select * from users limit 10',
  '',
  'a = 1 -- note\nwhere_x = 2',
  'select /*abc',
  'select 1 -- note\r+ 2',
  'SELECT id,name FROM users WHERE active=1 ORDER BY name',
  'SELECT id, name FROM users WHERE active = 1 ORDER BY name',
]

// Every clause the formatter breaks a line at, written both ways round.
const CLAUSES = [
  'INSERT INTO', 'DELETE FROM', 'GROUP BY', 'ORDER BY', 'LEFT OUTER JOIN', 'RIGHT OUTER JOIN', 'FULL OUTER JOIN',
  'INNER JOIN', 'LEFT JOIN', 'RIGHT JOIN', 'FULL JOIN', 'CROSS JOIN', 'NATURAL JOIN', 'UNION ALL', 'CREATE TABLE',
  'ALTER TABLE', 'DROP TABLE', 'SELECT', 'FROM', 'WHERE', 'HAVING', 'LIMIT', 'OFFSET', 'SET', 'VALUES', 'UNION',
  'EXCEPT', 'INTERSECT', 'JOIN', 'ON', 'AND', 'OR', 'RETURNING', 'WITH', 'UPDATE',
]
const clauseCases = CLAUSES.flatMap((clause) => [
  `${clause} a`,
  `${clause.toLowerCase()} a b`,
  `x ${clause} y`,
  `x ${clause.replace(' ', '  ')} y`,
  `x ${clause.replace(' ', '\n')} y`,
  `x ${clause.replace(' ', ' /* c */ ')} y`,
  `x ${clause.replace(' ', ' -- c\n')} y`,
  `(${clause} a)`,
  `select (${clause.toLowerCase()} a), b`,
  `${clause}`,
  `${clause};${clause}`,
])

const QUERIES = [
  'select a,b,c from t',
  'select a, b, c from t where x = 1 and y = 2 or z = 3',
  'SELECT u.id, u.name, COUNT(o.id) AS orders FROM users u LEFT JOIN orders o ON o.user_id = u.id WHERE u.active = 1 GROUP BY u.id, u.name HAVING COUNT(o.id) > 5 ORDER BY orders DESC LIMIT 10 OFFSET 20',
  'select * from (select a, b from t where c in (1, 2, 3)) x where x.a > 1',
  'insert into users (id, name, email) values (1, \'John\', \'j@x.com\'), (2, \'Jane\', \'jane@x.com\')',
  'update users set name = \'x\', email = \'y\' where id = 1 returning id, name',
  'delete from users where id in (select user_id from banned) and created < now() - interval \'1 day\'',
  'with recent as (select * from orders where created > \'2026-01-01\'), big as (select * from recent where total > 100) select * from big',
  'create table users (id serial primary key, name varchar(255) not null, email text unique, created timestamp default now())',
  'alter table users add column age int, drop column name',
  'drop table if exists users; drop table if exists orders;',
  'select a from t1 union all select a from t2 union select a from t3 except select a from t4 intersect select a from t5',
  'select case when a > 1 then \'x\' when a < 0 then \'y\' else \'z\' end as k, coalesce(b, 0) from t',
  'select a, b from t where name like \'%x%\' and id between 1 and 10 and c is not null and d in (select 1)',
  'select count(*), sum(a), avg(b), min(c), max(d) from t group by e',
  'select row_number() over (partition by a order by b desc) as rn, lag(c) over (order by d) from t',
  'select a::int, b::text, c->>\'k\', d#>>\'{a,b}\' from t where e @> \'{"a":1}\'::jsonb',
  'select `a`, `b` from `db`.`t` where `c` = "x" limit 1, 2',
  'select [a], [b] from [t] where [c] = @param and d = :named and e = ? and f = $1',
  'SELECT DATE_TRUNC(\'day\', created) d, ARRAY_AGG(x) FROM t, UNNEST(arr) AS x GROUP BY 1',
  'select * from a join b using (id) join c on c.a = a.id and c.b = b.id left join d on 1 = 1',
  'select a from t where b = 1;\nselect c from u where d = 2;\n\nupdate t set a = 1;',
  '-- leading comment\nselect a -- trailing\n, b /* block */ from t -- end',
  '/* header */ select 1',
  'select 1 /* a */ + /* b */ 2',
  'select a from t where b = \'it\'\'s\' and c = "q""uote"',
  'select \'a;b\', \'c,d\', \'(e)\', \'from\' from t',
  'merge into t using s on t.id = s.id when matched then update set a = s.a when not matched then insert (id) values (s.id)',
  'explain analyze select * from t',
  'begin; update a set b = 1; commit;',
  'grant select on t to u; revoke all on t from u',
  'select * from t order by a asc, b desc nulls last',
  'select distinct a, b from t',
  'select top 10 a from t',
  'select a from t limit 5 offset 10',
  'create index idx on t (a, b desc)',
  'create view v as select a, b from t where c = 1',
  'select * from t where a = 1\n\n\n  and b = 2\n\t\tor c = 3',
  '  \n\n  select   1   \n\n  ',
  'SELECT\n  a,\n  b\nFROM\n  t\nWHERE\n  c = 1',
  'select a, (select b, c from u where d = 1), e from t',
  'select a, f(b, c, (d, e)), g from t where h in (1, 2, (3, 4))',
  'select * from t where (a = 1 and b = 2) or (c = 3 and (d = 4 or e = 5))',
  'select (a)',
  'select ((((a))))',
  'select a)',
  'select a))) from t',
  ')))select a from t where b = 1',
  'select a from t where (b = 1',
  'select ((a from t where b = 1',
  'select a from (select b from (select c from t))',
  'select a from (select b from (select c from t)) where d = 1 and e = 2',
  '(select a) union (select b)',
  '(select a from t where b = 1) union all (select c from u where d = 2) order by 1',
]

// Words, literals, operators, comments.
const TOKENS = [
  'select', 'SELECT', 'Select', 'from', 'where', 'and', 'or', 'not', 'null', 'true', 'false', 'as', 'by', 'order', 'group',
  'a', 'b', 'x1', '_x', 'a_b', '@v', '#t', '$1', 'é', 'Café', 'ünion', 'ſelect', 'ǆ', 'ß', 'İ', 'ı', '日本語', '😀',
  '1', '10', '1.5', '1.2.3', '.5', '5.', '1e5', '0x1F', '1x', '٣', ',', ';', '(', ')', '.', '..', '*', '+', '-', '/', '%', '=',
  '<', '>', '<=', '>=', '<>', '!=', '||', '&&', '::', '->', '->>', '#>', '@>', '?', ':', ':a', '|', '&', '^', '~', '!',
  "'x'", "'a b'", "''", "''''", "'it''s'", "'a;b'", "'(x'", "'x", "'", '"q"', '"a b"', '""', '"x', '"', '`b`', '`a b`', '`x', '`',
  '--', '-- c', '-- c\n', '--c\r\n', '-- c\r', '/* c */', '/**/', '/*', '/*/', '/* a', '*/', '/', ' ', '  ', '\n', '\t', '\r\n', '\r',
  ' ', ' ', '\u0085', ' ', '﻿', '\u0000', '\u0001', '[', ']', '{', '}', '\\', '\\\'', '`', '@', '#', '$',
  'group by', 'order by', 'insert into', 'delete from', 'left join', 'union all', 'create table', 'inner  join',
]
const SPACES = ['', ' ', ' ', ' ', '  ', '\n', '\t']

const soup = (count, max) =>
  Array.from({ length: count }, () =>
    Array.from({ length: 1 + below(max) }, () => pick(TOKENS)).join(pick(SPACES)),
  )

// Parentheses in every order among the words that start a line, a few of them nested far.
const PAREN_TOKENS = ['(', '(', ')', ')', '((', '))', 'f(', 'select', 'a', 'b', ',', 'from', 't', 'and', 'or', 'where', 'union', ';', ' ', ' ', "'x'", '-- c\n', '/* c */', 'on', 'join', 'group by', 'in', '.', '*']
const parenSoup = Array.from({ length: 600 }, () =>
  Array.from({ length: 2 + below(40) }, () => pick(PAREN_TOKENS)).join(pick(['', ' ', ' '])),
)

// Queries a person might write, drawn from pieces so the clauses meet in every order.
const COLS = ['a', 'b', 'c', '*', 'u.id', 'count(*)', 'f(x, y)', "'s'", '1', 'a as b', 'case when a then b end', '(select 1)']
const TABLES = ['t', 'users u', 'db.t', '"T"', '`t`', '(select a from b) x', 't1, t2']
const CONDS = ['a = 1', 'b in (1, 2)', "c like 'x%'", 'd is null', 'e between 1 and 2', '(f or g)', 'not h', 'i > (select 1)']
const JOINS = ['join', 'left join', 'inner join', 'cross join', 'full outer join', 'natural join']
const TAILS = ['', ' order by a', ' order by a desc, b', ' group by a having count(*) > 1', ' limit 10', ' limit 10 offset 5', ' returning id', ';', '; ']
const query = (depth) => {
  const cols = Array.from({ length: 1 + below(4) }, () => pick(COLS)).join(pick([', ', ',', ' , ', ',\n']))
  let sql = `${pick(['select', 'SELECT', 'select distinct'])} ${cols} ${pick(['from', 'FROM'])} ${pick(TABLES)}`
  if (below(3) === 0) sql += ` ${pick(JOINS)} ${pick(TABLES)} on ${pick(CONDS)}`
  if (below(2) === 0) sql += ` where ${Array.from({ length: 1 + below(3) }, () => pick(CONDS)).join(pick([' and ', ' or ', '\nand ', ' AND ']))}`
  if (depth > 0 && below(3) === 0) sql += ` ${pick(['union', 'union all', 'except'])} ${query(depth - 1)}`
  if (depth > 0 && below(4) === 0) sql = `(${sql})`
  return sql + pick(TAILS)
}
const statements = Array.from({ length: 1000 }, () =>
  Array.from({ length: 1 + below(3) }, () => query(2)).join(pick(['', ' ', '\n', ';\n', '; '])),
)

// Parentheses: balanced, unbalanced, and clauses inside and outside them.
const parens = [1, 2, 3, 8, 20, 62, 63, 64, 65, 100, 500].flatMap((depth) => [
  `select ${'('.repeat(depth)}a${')'.repeat(depth)} from t where b = 1`,
  `${'('.repeat(depth)}select a from t${')'.repeat(depth)} order by a`,
  `select ${'f('.repeat(depth)}a${')'.repeat(depth)}, b from t`,
  '('.repeat(depth) + ' select a from t',
  ')'.repeat(depth) + ' select a from t where b = 1',
  `select a from t where b ${')'.repeat(depth)} and c = 1`,
  `select ${'('.repeat(depth)}${')'.repeat(depth + 1)} from t where x = 1`,
  `select ${'(select a from t)'.repeat(Math.min(depth, 30))}`,
])

// Blank to JavaScript's `trim` or not, and not SQL at all.
const ODD = [
  ' ', '\n\t ', '\r\n', '  ', '﻿', '\u0085', ' ', '​', '﻿select 1﻿', '\u0085select 1\u0085',
  'select 1 ', ' select 1 ', '​select 1', 'not sql at all', '{"json": true}', 'body { color: red }', '<div>x</div>',
  'x', '1', ';', ';;;', ',', ',,,', '()', '.', '-', '--', '/*', "'", '"', '`', 'select', 'from', 'and', 'or',
  'select\u0000from\u0001where', 'a\u0000b', 'é', '😀', 'select 😀 from 日本語 where Café = ünion',
  'ſelect a ſrom t', 'ǆ', 'ß from İt', 'sELECT', 'FrOm', 'ﬁelect', 'select a from t', 'select a',
  'select\ta\rfrom\r\nt\nwhere\vb\fc', 'select a from t where b',
]

const sources = [...SPEC, ...clauseCases, ...QUERIES, ...ODD, ...statements, ...parens, ...soup(1500, 14), ...soup(300, 60), ...parenSoup]

const answer = (source, index) => {
  const other = OTHER_INDENTS[index % OTHER_INDENTS.length]
  const two = format(source, 'sql', 2)
  return {
    source,
    two,
    four: format(source, 'sql', 4),
    agree: DIALECTS.every((dialect) => format(source, dialect, 2) === two),
    ...(index % 7 === 0 ? { other: { indent: other, out: format(source, 'sql', other) } } : {}),
  }
}
const cases = [...new Set(sources)].map(answer)

// Sources too long to keep: written out by the test from `unit` and `times`.
const fnv1a = (text) => {
  let hash = 0xcbf29ce484222325n
  for (const byte of new TextEncoder().encode(text)) {
    hash ^= BigInt(byte)
    hash = (hash * 0x100000001b3n) & 0xffffffffffffffffn
  }
  return hash.toString(16).padStart(16, '0')
}
const HUGE = [
  ['select a, b from t where c = 1 and d = 2 order by a;\n', 4000],
  ['select (', 20000],
  [')', 40000],
  ['(', 40000],
  ["'", 40000],
  ['select a, ', 20000],
  ['-- c\n', 20000],
  ['/*', 20000],
  ['and ', 20000],
  ['group by ', 10000],
  ['a.', 40000],
  ['(select a from t) union ', 6000],
]
const huge = HUGE.map(([unit, times]) => {
  const source = unit.repeat(times)
  const out = (text) => ({ length: text.length, hash: fnv1a(text) })
  return { unit, times, two: out(format(source, 'sql', 2)), four: out(format(source, 'sql', 4)) }
})

process.stdout.write(`${JSON.stringify({ cases, huge })}\n`)
