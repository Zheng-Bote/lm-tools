//! Lesender Zugriff auf SQLite.

use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use rusqlite::limits::Limit;
use rusqlite::types::ValueRef;
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use serde_json::{Value, json};
use std::path::Path;
use std::time::{Duration, Instant};

const TIME_LIMIT: Duration = Duration::from_secs(30);
/// Größter einzelner Wert, damit etwa `zeroblob(1000000000)` nicht den Speicher füllt.
const MAX_VALUE_BYTES: i32 = 64 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("{0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error("only read-only SELECT queries are allowed")]
    NotReadOnly,
    #[error("the query was stopped after {} seconds", TIME_LIMIT.as_secs())]
    Timeout,
    #[error("table {0:?} does not exist")]
    UnknownTable(String),
}

#[derive(Debug, Serialize)]
pub struct ColumnStats {
    pub non_null: i64,
    pub nulls: i64,
    pub distinct: i64,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub avg: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct Column {
    pub name: String,
    pub r#type: String,
    pub primary_key: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stats: Option<ColumnStats>,
}

#[derive(Debug, Serialize)]
pub struct Table {
    pub name: String,
    pub rows: i64,
    pub columns: Vec<Column>,
}

#[derive(Debug, Serialize)]
pub struct Info {
    pub r#type: &'static str,
    /// Version der eingebauten SQLite-Bibliothek; Datenbankdateien haben keine eigene.
    pub library_version: &'static str,
    pub size_bytes: u64,
    pub encoding: String,
    pub journal_mode: String,
    pub user_version: i64,
    pub tables: Vec<Table>,
    pub views: Vec<String>,
    pub indexes: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Rows {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
    /// Es gab mehr Zeilen als erlaubt.
    pub truncated: bool,
}

fn open(path: &Path) -> Result<Connection, DbError> {
    // Ohne diese Prüfung meldet SQLite nur „unable to open database file“.
    std::fs::metadata(path)?;
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let connection = Connection::open_with_flags(path, flags)?;
    connection.busy_timeout(Duration::from_secs(5))?;
    Ok(connection)
}

fn quote(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

pub fn info(path: &Path) -> Result<Info, DbError> {
    let db = open(path)?;
    let names = |kind: &str| -> Result<Vec<String>, DbError> {
        let mut statement = db.prepare(
            "SELECT name FROM sqlite_master WHERE type = ?1 AND name NOT LIKE 'sqlite\\_%' \
             ESCAPE '\\' ORDER BY name",
        )?;
        let names = statement.query_map([kind], |row| row.get(0))?;
        Ok(names.collect::<Result<_, _>>()?)
    };
    let tables = names("table")?
        .into_iter()
        .map(|name| {
            let rows = db.query_row(
                &format!("SELECT count(*) FROM {}", quote(&name)),
                [],
                |row| row.get(0),
            )?;
            let mut statement =
                db.prepare("SELECT name, type, pk FROM pragma_table_info(?1) ORDER BY cid")?;
            let columns = statement
                .query_map([&name], |row| {
                    Ok(Column {
                        name: row.get(0)?,
                        r#type: row.get(1)?,
                        primary_key: row.get::<_, i64>(2)? > 0,
                        stats: None,
                    })
                })?
                .collect::<Result<_, _>>()?;
            Ok(Table {
                name,
                rows,
                columns,
            })
        })
        .collect::<Result<_, DbError>>()?;
    Ok(Info {
        r#type: "sqlite",
        library_version: rusqlite::version(),
        size_bytes: std::fs::metadata(path)?.len(),
        encoding: db.pragma_query_value(None, "encoding", |row| row.get(0))?,
        journal_mode: db.pragma_query_value(None, "journal_mode", |row| row.get(0))?,
        user_version: db.pragma_query_value(None, "user_version", |row| row.get(0))?,
        tables,
        views: names("view")?,
        indexes: names("index")?,
    })
}

/// Wie [`info`], berechnet aber zusätzlich deterministische Spalten-Statistiken
/// unter aktivem Read-only-Authorizer, 64-MiB-Limit und gemeinsamem 30-Sekunden-Zeitlimit.
pub fn info_with_stats(path: &Path, table_filter: Option<&str>) -> Result<Info, DbError> {
    let mut info = info(path)?;
    if let Some(wanted) = table_filter {
        if !info.tables.iter().any(|table| table.name == wanted) {
            return Err(DbError::UnknownTable(wanted.to_owned()));
        }
        info.tables.retain(|table| table.name == wanted);
    }

    let mut db = open(path)?;
    db.set_limit(Limit::SQLITE_LIMIT_LENGTH, MAX_VALUE_BYTES)?;
    db.authorizer(Some(|context: AuthContext<'_>| authorize(&context)))?;
    let started = Instant::now();
    db.progress_handler(10_000, Some(move || started.elapsed() > TIME_LIMIT))?;

    for table in &mut info.tables {
        let quoted_table = quote(&table.name);
        for column in &mut table.columns {
            let col = quote(&column.name);
            let sql = format!(
                "SELECT \
                    COUNT({col}), \
                    COUNT(DISTINCT {col}), \
                    MIN(CASE WHEN typeof({col}) IN ('integer', 'real') THEN CAST({col} AS REAL) END), \
                    MAX(CASE WHEN typeof({col}) IN ('integer', 'real') THEN CAST({col} AS REAL) END), \
                    AVG(CASE WHEN typeof({col}) IN ('integer', 'real') THEN CAST({col} AS REAL) END) \
                 FROM {quoted_table}"
            );
            let (non_null, distinct, min, max, avg): (
                i64,
                i64,
                Option<f64>,
                Option<f64>,
                Option<f64>,
            ) = db
                .query_row(&sql, [], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                })
                .map_err(classify)?;
            column.stats = Some(ColumnStats {
                non_null,
                nulls: table.rows.saturating_sub(non_null),
                distinct,
                min,
                max,
                avg,
            });
        }
    }
    Ok(info)
}

/// Die `CREATE`-Anweisungen, mit denen das Modell die Datenbank kennenlernt.
pub fn schema(path: &Path) -> Result<String, DbError> {
    let db = open(path)?;
    let mut statement = db.prepare(
        "SELECT sql FROM sqlite_master WHERE type IN ('table', 'view') AND sql IS NOT NULL \
         AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\' ORDER BY name",
    )?;
    let parts: Vec<String> = statement
        .query_map([], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    Ok(parts.join(";\n"))
}

/// Erlaubt beim Übersetzen einer Abfrage nur das Lesen. Das sperrt auch `ATTACH`
/// und `PRAGMA`, die der lesende Modus durchließe.
fn authorize(context: &AuthContext<'_>) -> Authorization {
    match context.action {
        AuthAction::Select | AuthAction::Read { .. } | AuthAction::Recursive => {
            Authorization::Allow
        }
        AuthAction::Function { function_name }
            if !function_name.eq_ignore_ascii_case("load_extension") =>
        {
            Authorization::Allow
        }
        _ => Authorization::Deny,
    }
}

pub fn query(path: &Path, sql: &str, limit: usize) -> Result<Rows, DbError> {
    let mut db = open(path)?;
    db.set_limit(Limit::SQLITE_LIMIT_LENGTH, MAX_VALUE_BYTES)?;
    db.authorizer(Some(|context: AuthContext<'_>| authorize(&context)))?;
    let started = Instant::now();
    db.progress_handler(10_000, Some(move || started.elapsed() > TIME_LIMIT))?;

    // `prepare` lehnt mehrere Anweisungen auf einmal ab.
    let mut statement = db.prepare(sql).map_err(classify)?;
    if !statement.readonly() || statement.column_count() == 0 {
        return Err(DbError::NotReadOnly);
    }
    let columns: Vec<String> = statement.column_names().map(str::to_owned).collect();
    let mut result = Rows {
        rows: Vec::new(),
        truncated: false,
        columns,
    };
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next().map_err(classify)? {
        if result.rows.len() == limit {
            result.truncated = true;
            break;
        }
        let values = (0..result.columns.len())
            .map(|index| Ok(to_json(row.get_ref(index)?)))
            .collect::<Result<_, DbError>>()?;
        result.rows.push(values);
    }
    Ok(result)
}

fn classify(error: rusqlite::Error) -> DbError {
    match error.sqlite_error_code() {
        Some(rusqlite::ErrorCode::AuthorizationForStatementDenied) => DbError::NotReadOnly,
        Some(rusqlite::ErrorCode::OperationInterrupted) => DbError::Timeout,
        _ => DbError::Sqlite(error),
    }
}

fn to_json(value: ValueRef<'_>) -> Value {
    match value {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(number) => json!(number),
        ValueRef::Real(number) => json!(number),
        ValueRef::Text(text) => json!(String::from_utf8_lossy(text)),
        ValueRef::Blob(blob) => json!(format!("<BLOB, {} bytes>", blob.len())),
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn sample() -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.db");
        let db = Connection::open(&path).unwrap();
        db.execute_batch(
            "CREATE TABLE kunden (id INTEGER PRIMARY KEY, name TEXT, ort TEXT);
             CREATE TABLE \"selt\"\"sam\" (x BLOB);
             CREATE INDEX nach_ort ON kunden (ort);
             CREATE VIEW berliner AS SELECT * FROM kunden WHERE ort = 'Berlin';
             INSERT INTO kunden (name, ort) VALUES ('Ada', 'Berlin'), ('Bo', NULL), ('Cy', 'Ulm');
             INSERT INTO \"selt\"\"sam\" VALUES (x'0102');",
        )
        .unwrap();
        (dir, path)
    }

    #[test]
    fn info_describes_the_database() {
        let (_dir, path) = sample();
        let info = info(&path).unwrap();
        assert_eq!(info.tables.len(), 2);
        assert_eq!(info.tables[0].name, "kunden");
        assert_eq!(info.tables[0].rows, 3);
        assert!(info.tables[0].columns[0].primary_key);
        assert_eq!(info.tables[1].rows, 1);
        assert_eq!(info.views, ["berliner"]);
        assert_eq!(info.indexes, ["nach_ort"]);
        assert!(info.size_bytes > 0);
    }

    #[test]
    fn query_returns_rows_and_marks_truncation() {
        let (_dir, path) = sample();
        let result = query(&path, "SELECT name, ort FROM kunden ORDER BY id;", 2).unwrap();
        assert_eq!(result.columns, ["name", "ort"]);
        assert_eq!(
            result.rows,
            [
                vec![json!("Ada"), json!("Berlin")],
                vec![json!("Bo"), Value::Null]
            ]
        );
        assert!(result.truncated);
        assert!(!query(&path, "SELECT * FROM berliner", 1).unwrap().truncated);
        let blob = query(&path, "SELECT x FROM \"selt\"\"sam\"", 1).unwrap();
        assert_eq!(blob.rows[0][0], "<BLOB, 2 bytes>");
    }

    #[test]
    fn everything_but_reading_is_rejected() {
        let (dir, path) = sample();
        let before = std::fs::read(&path).unwrap();
        let other = dir.path().join("neu.db");
        let attach = format!("ATTACH '{}' AS neu", other.display());
        for sql in [
            "DELETE FROM kunden",
            "INSERT INTO kunden (name) VALUES ('x') RETURNING id",
            "DROP TABLE kunden",
            "CREATE TEMP TABLE t (x)",
            "PRAGMA journal_mode = WAL",
            "PRAGMA table_info(kunden)",
            "BEGIN",
            "VACUUM",
            attach.as_str(),
        ] {
            let error = query(&path, sql, 10).unwrap_err();
            assert!(matches!(error, DbError::NotReadOnly), "{sql}: {error}");
        }
        assert!(query(&path, "SELECT load_extension('x')", 10).is_err());
        assert!(query(&path, "SELECT 1; DELETE FROM kunden", 10).is_err());
        assert!(query(&path, "SELECT zeroblob(1000000000)", 1).is_err());
        assert!(!other.exists());
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }

    #[test]
    fn missing_file_is_not_created() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fehlt.db");
        assert!(info(&path).is_err());
        assert!(!path.exists());
    }

    #[test]
    fn info_with_stats_profiles_columns_and_supports_table_filter() {
        let (_dir, path) = sample();
        let profiled = info_with_stats(&path, None).unwrap();
        let kunden = &profiled.tables[0];
        // id: 1, 2, 3
        let id_stats = kunden.columns[0].stats.as_ref().unwrap();
        assert_eq!(
            (id_stats.non_null, id_stats.nulls, id_stats.distinct),
            (3, 0, 3)
        );
        assert_eq!(id_stats.min, Some(1.0));
        assert_eq!(id_stats.max, Some(3.0));
        assert_eq!(id_stats.avg, Some(2.0));
        // ort: 'Berlin', NULL, 'Ulm' -> keine numerischen Werte
        let ort_stats = kunden.columns[2].stats.as_ref().unwrap();
        assert_eq!(
            (ort_stats.non_null, ort_stats.nulls, ort_stats.distinct),
            (2, 1, 2)
        );
        assert_eq!(
            (ort_stats.min, ort_stats.max, ort_stats.avg),
            (None, None, None)
        );

        // Tabelle mit Anführungszeichen im Namen und BLOB-Spalte funktioniert ebenfalls.
        let weird = info_with_stats(&path, Some("selt\"sam")).unwrap();
        assert_eq!(weird.tables.len(), 1);
        let blob_stats = weird.tables[0].columns[0].stats.as_ref().unwrap();
        assert_eq!(
            (blob_stats.non_null, blob_stats.nulls, blob_stats.distinct),
            (1, 0, 1)
        );
        assert!(blob_stats.min.is_none());

        // Unbekannte Tabelle liefert UnknownTable.
        assert!(matches!(
            info_with_stats(&path, Some("fehlt")),
            Err(DbError::UnknownTable(_))
        ));
    }
}
