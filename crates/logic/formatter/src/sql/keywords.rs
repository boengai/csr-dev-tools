//! The words the formatter uppercases.

/// The keyword `text` spells, uppercased. Every keyword starts with a letter, and
/// only a letter uppercases to one, so no other token is copied or looked up.
pub(super) fn keyword(text: &str) -> Option<String> {
    let upper = text
        .starts_with(char::is_alphabetic)
        .then(|| text.to_uppercase())?;
    SQL_KEYWORDS
        .binary_search(&upper.as_str())
        .is_ok()
        .then_some(upper)
}

// In ascending order, for the binary search. Packed: one word to a line would
// pass the file size limit.
#[rustfmt::skip]
const SQL_KEYWORDS: &[&str] = &[
    "ABORT", "ABS", "ACTION", "ADD", "AFTER", "AGE", "ALL", "ALTER", "ALWAYS", "ANALYZE", "AND",
    "ANY", "APPROX_COUNT_DISTINCT", "ARRAY", "ARRAY_AGG", "AS", "ASC", "ATTACH", "AUTOINCREMENT",
    "AUTO_INCREMENT", "AVG", "BEFORE", "BEGIN", "BETWEEN", "BIGINT", "BIGNUMERIC", "BIGSERIAL",
    "BINARY", "BIT", "BIT_AND", "BIT_OR", "BLOB", "BOOL", "BOOLEAN", "BOOL_AND", "BOOL_OR", "BY",
    "BYTEA", "BYTES", "CALL", "CASCADE", "CASE", "CAST", "CEIL", "CHAR", "CHARACTER", "CHARSET",
    "CHECK", "CIDR", "CLOSE", "COALESCE", "COLLATE", "COLUMN", "COMMIT", "CONCAT", "CONCURRENTLY",
    "CONDITION", "CONFLICT", "CONSTRAINT", "CONTAINS", "CONTINUE", "COST", "COUNT", "COUNTIF",
    "CREATE", "CROSS", "CUBE", "CUME_DIST", "CURRENT", "CURRENT_DATE", "CURRENT_DATETIME",
    "CURRENT_TIME", "CURRENT_TIMESTAMP", "CURSOR", "DATA", "DATABASE", "DATE", "DATETIME",
    "DATETIME_ADD", "DATETIME_SUB", "DATETIME_TRUNC", "DATE_ADD", "DATE_PART", "DATE_SUB",
    "DATE_TRUNC", "DECIMAL", "DECLARE", "DEFAULT", "DEFERRABLE", "DEFERRED", "DEFINER", "DELETE",
    "DENSE_RANK", "DESC", "DETACH", "DETERMINISTIC", "DIAGNOSTICS", "DISTINCT", "DIV", "DO",
    "DOUBLE", "DROP", "EACH", "ELSE", "END", "ENGINE", "ENUM", "ESCAPE", "EVERY", "EXCEPT",
    "EXCLUDE", "EXCLUSIVE", "EXISTS", "EXIT", "EXPLAIN", "EXTENSION", "EXTRACT", "FAIL", "FALSE",
    "FARM_FINGERPRINT", "FETCH", "FILTER", "FIRST", "FIRST_VALUE", "FLOAT", "FLOAT64", "FLOOR",
    "FOLLOWING", "FOR", "FOREIGN", "FORMAT", "FROM", "FULL", "FUNCTION", "GENERATED",
    "GENERATE_ARRAY", "GENERATE_DATE_ARRAY", "GEOGRAPHY", "GEOMETRY", "GEOMETRYCOLLECTION", "GET",
    "GLOB", "GRANTED", "GREATEST", "GROUP", "GROUPING", "GROUPS", "HANDLER", "HAVING", "IF",
    "IFNULL", "IGNORE", "ILIKE", "IMMEDIATE", "IMMUTABLE", "IN", "INDEX", "INDEXED", "INET",
    "INHERITS", "INITIALLY", "INNER", "INSERT", "INSTEAD", "INT", "INT64", "INTEGER", "INTERSECT",
    "INTERVAL", "INTO", "INVOKER", "IS", "ISNULL", "ITERATE", "JOIN", "JSON", "JSONB", "KEY", "LAG",
    "LANGUAGE", "LAST", "LAST_VALUE", "LATERAL", "LEAD", "LEAST", "LEAVE", "LEFT", "LENGTH", "LIKE",
    "LIMIT", "LINESTRING", "LONGBLOB", "LONGTEXT", "LOOP", "LOWER", "LTRIM", "MACADDR", "MATCH",
    "MATERIALIZED", "MAX", "MEDIUMBLOB", "MEDIUMINT", "MEDIUMTEXT", "MIN", "MOD", "MODIFIES",
    "MONEY", "MULTILINESTRING", "MULTIPOINT", "MULTIPOLYGON", "NATURAL", "NEXT", "NO", "NOT",
    "NOTHING", "NOTNULL", "NOW", "NTH_VALUE", "NTILE", "NULL", "NULLIF", "NULLS", "NUMERIC", "OF",
    "OFFSET", "ON", "ONLY", "OPEN", "OR", "ORDER", "ORDINALITY", "OUTER", "OVER", "OVERLAY",
    "OWNER", "PARALLEL", "PARSE_DATE", "PARSE_TIMESTAMP", "PARTITION", "PERCENT_RANK", "PLAN",
    "PLPGSQL", "POINT", "POLYGON", "POSITION", "POWER", "PRAGMA", "PRECEDING", "PRIMARY",
    "PRIVILEGES", "PROCEDURE", "QUERY", "RAISE", "RANDOM", "RANGE", "RANK", "READS", "REAL",
    "RECURSIVE", "REFERENCES", "REGCLASS", "REGEXP", "REGTYPE", "REINDEX", "RELEASE", "RENAME",
    "REPEAT", "REPLACE", "RESIGNAL", "RESTRICT", "RETURN", "RETURNING", "RETURNS", "RIGHT", "RLIKE",
    "ROLLBACK", "ROLLUP", "ROUND", "ROW", "ROWS", "ROW_NUMBER", "RTRIM", "SAFE", "SAFE_CAST",
    "SAFE_DIVIDE", "SAVEPOINT", "SCHEMA", "SECURITY", "SELECT", "SEPARATOR", "SERIAL", "SET",
    "SETS", "SIGN", "SIGNAL", "SIGNED", "SIMILAR", "SMALLINT", "SMALLSERIAL", "SOME", "SOUNDS",
    "SQL", "SQRT", "STABLE", "STACKED", "STRING", "STRING_AGG", "STRUCT", "SUBSTRING", "SUM",
    "SUPPORT", "TABLE", "TABLESAMPLE", "TABLESPACE", "TEMP", "TEMPORARY", "TEXT", "THEN", "TIES",
    "TIME", "TIMESTAMP", "TIMESTAMP_ADD", "TIMESTAMP_SUB", "TIMESTAMP_TRUNC", "TINYBLOB", "TINYINT",
    "TINYTEXT", "TO", "TO_CHAR", "TO_DATE", "TO_NUMBER", "TO_TIMESTAMP", "TRANSACTION", "TRIGGER",
    "TRIM", "TRUE", "TRUNC", "TSQUERY", "TSVECTOR", "UNBOUNDED", "UNDO", "UNION", "UNIQUE",
    "UNLOGGED", "UNNEST", "UNSAFE", "UNSIGNED", "UPDATE", "UPPER", "USING", "UUID", "VACUUM",
    "VALUES", "VARBIT", "VARCHAR", "VIEW", "VIRTUAL", "VOLATILE", "WHEN", "WHERE", "WHILE",
    "WINDOW", "WITH", "WITHIN", "WITHOUT", "XML", "XOR", "YEAR", "ZEROFILL",
];

#[cfg(test)]
mod tests {
    use super::{SQL_KEYWORDS, keyword};

    #[test]
    fn every_keyword_is_found_however_it_is_typed() {
        for &word in SQL_KEYWORDS {
            assert_eq!(keyword(&word.to_lowercase()).as_deref(), Some(word));
        }
    }

    // A binary search misses words in a list that is out of order, without a
    // sound.
    #[test]
    fn the_keywords_ascend_with_none_repeated() {
        let out_of_order: Vec<_> = SQL_KEYWORDS
            .windows(2)
            .filter(|pair| pair[0] >= pair[1])
            .collect();
        assert!(out_of_order.is_empty(), "{out_of_order:?}");
    }

    // What lets a token that starts with anything but a letter go unread.
    #[test]
    fn only_a_letter_can_start_a_word_that_uppercases_to_a_keyword() {
        assert!(
            SQL_KEYWORDS
                .iter()
                .all(|word| word.starts_with(|c: char| c.is_ascii_uppercase()))
        );
        let others: Vec<char> = (char::MIN..=char::MAX)
            .filter(|c| !c.is_alphabetic())
            .filter(|c| c.to_uppercase().any(|upper| upper.is_ascii_uppercase()))
            .collect();
        assert!(others.is_empty(), "{others:?}");
    }
}
