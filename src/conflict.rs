//! Whether the database ended a transaction for another one at the same moment.

/// Whether a database error means that the transaction ran into another one at the same moment.
///
/// Running the whole transaction again may then work. These are a deadlock, a serialization failure, a lock it waited
/// for in vain, a row changed since it was read, and a database that is busy or locked.
///
/// `code` is the error's SQLSTATE on `PostgreSQL`, `MySQL` and `MariaDB`, and the result code as a number on `SQLite`.
/// `mysql_errno` is the error number of `MySQL` and `MariaDB`, and none on the others. The framework's
/// `db::ServerError` has both fields under these names, and its `transaction_with_attempts` runs a transaction again
/// for the same errors.
///
/// ```
/// use laravel_rust_support::is_transaction_conflict;
///
/// assert!(is_transaction_conflict(Some("40P01"), None)); // a deadlock on PostgreSQL
/// assert!(is_transaction_conflict(Some("HY000"), Some(1205))); // a lock waited for in vain on MySQL
/// assert!(!is_transaction_conflict(Some("23505"), None)); // a duplicate
/// ```
#[must_use]
pub fn is_transaction_conflict(code: Option<&str>, mysql_errno: Option<u16>) -> bool {
    if let Some(errno) = mysql_errno {
        // The row changed since it was read (MariaDB), the wait for a lock was too long, a deadlock.
        return matches!(errno, 1020 | 1205 | 1213);
    }

    code.is_some_and(|code| matches!(code, "40P01" | "40001") || is_sqlite_busy_or_locked(code))
}

/// Whether `code` is `SQLite`'s `SQLITE_BUSY` (5) or `SQLITE_LOCKED` (6). An extended code, such as 517 for
/// `SQLITE_BUSY_SNAPSHOT`, has the primary one in its low byte. A SQLSTATE has five characters, `SQLite`'s codes have
/// at most four.
fn is_sqlite_busy_or_locked(code: &str) -> bool {
    code.len() < 5 && code.parse::<u16>().is_ok_and(|code| matches!(code & 0xff, 5 | 6))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_conflict_with_another_transaction_is_told_on_every_database() {
        for (code, errno) in [
            ("40P01", None),
            ("40001", None),
            ("HY000", Some(1020)),
            ("HY000", Some(1205)),
            ("40001", Some(1213)),
            ("5", None),
            ("261", None),
            ("517", None),
            ("6", None),
            ("262", None),
        ] {
            assert!(is_transaction_conflict(Some(code), errno), "{code} {errno:?}");
        }
    }

    #[test]
    fn any_other_error_is_no_conflict() {
        for (code, errno) in [
            (Some("23505"), None),
            (Some("57014"), None),
            (Some("23000"), Some(1062)),
            (Some("HY000"), Some(1206)),
            (Some("2067"), None),
            (Some("1"), None),
            // Read as numbers, their low bytes would be SQLite's 5 and 6.
            (Some("01029"), None),
            (Some("22022"), None),
            (Some(""), None),
            (None, None),
        ] {
            assert!(!is_transaction_conflict(code, errno), "{code:?} {errno:?}");
        }
    }
}
