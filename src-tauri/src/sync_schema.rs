#[allow(unused_imports)]
use crate::prelude::*;

// --- Sync groundwork (step 1) --- //
// Every user-data table gets a `sync_ts` column (ms since epoch of the last change),
// and deletes are recorded in `sync_tombstones`. Both are maintained by SQLite
// triggers, so none of the existing queries had to change.
// Lists also get a `sync_uuid`, because `list_id` differs between devices.

const NOW_MS: &str = "CAST((julianday('now') - 2440587.5) * 86400000 AS INTEGER)";

struct SyncTable {
    table: &'static str,
    // SQL expression (using the NEW./OLD. prefix placeholder `{r}`) giving the row's sync key as text
    key: &'static str,
    // Extra guard so a trigger never writes a NULL key
    guard: &'static str,
}

fn tables() -> Vec<SyncTable> {
    vec![
        SyncTable { table: "user_watchlist", key: "CAST({r}.media_id AS TEXT)", guard: "1" },
        SyncTable { table: "user_favorites", key: "CAST({r}.media_id AS TEXT)", guard: "1" },
        SyncTable { table: "user_downloads", key: "CAST({r}.media_id AS TEXT)", guard: "1" },
        SyncTable { table: "favorite_people", key: "CAST({r}.person_id AS TEXT)", guard: "1" },
        SyncTable {
            table: "watched_episodes",
            key: "{r}.media_id || ':' || {r}.season_number || ':' || {r}.episode_number",
            guard: "1",
        },
        SyncTable { table: "user_lists", key: "{r}.sync_uuid", guard: "{r}.sync_uuid IS NOT NULL" },
        SyncTable {
            table: "list_items",
            key: "(SELECT sync_uuid FROM user_lists WHERE list_id = {r}.list_id) || ':' || {r}.media_id",
            guard: "(SELECT sync_uuid FROM user_lists WHERE list_id = {r}.list_id) IS NOT NULL",
        },
    ]
}

fn has_column(conn: &Connection, table: &str, column: &str) -> rusqlite::Result<bool> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", table))?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let name: String = row.get(1)?;
        if name == column {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn init_sync_schema(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS sync_tombstones (
            tbl TEXT NOT NULL,
            key TEXT NOT NULL,
            deleted_ts INTEGER NOT NULL,
            PRIMARY KEY (tbl, key)
        )",
        [],
    )?;

    // While the sync applies a peer's rows this table holds one row, so the
    // triggers keep the peer's timestamp instead of stamping "now".
    conn.execute("CREATE TABLE IF NOT EXISTS sync_applying (x INTEGER)", [])?;
    conn.execute("DELETE FROM sync_applying", [])?;

    // 1) columns
    for t in tables() {
        if !has_column(conn, t.table, "sync_ts")? {
            conn.execute(
                &format!("ALTER TABLE {} ADD COLUMN sync_ts INTEGER NOT NULL DEFAULT 0", t.table),
                [],
            )?;
        }
    }
    if !has_column(conn, "user_lists", "sync_uuid")? {
        conn.execute("ALTER TABLE user_lists ADD COLUMN sync_uuid TEXT", [])?;
    }
    // Existing lists get a stable id (done before the triggers exist, so sync_ts stays 0)
    conn.execute(
        "UPDATE user_lists SET sync_uuid = lower(hex(randomblob(16))) WHERE sync_uuid IS NULL",
        [],
    )?;
    conn.execute(
        "CREATE UNIQUE INDEX IF NOT EXISTS idx_user_lists_sync_uuid ON user_lists(sync_uuid)",
        [],
    )?;

    // 2) triggers (dropped and recreated so changes to this file always take effect)
    for t in tables() {
        let name = t.table;
        let new_key = t.key.replace("{r}", "NEW");
        let old_key = t.key.replace("{r}", "OLD");
        let old_guard = t.guard.replace("{r}", "OLD");

        for suffix in ["ai", "au", "ad"] {
            conn.execute(&format!("DROP TRIGGER IF EXISTS sync_{}_{}", name, suffix), [])?;
        }

        // After insert: give new lists a uuid, stamp the row, and clear any tombstone for this key
        let uuid_step = if name == "user_lists" {
            "UPDATE user_lists SET sync_uuid = lower(hex(randomblob(16))) WHERE rowid = NEW.rowid AND sync_uuid IS NULL;"
        } else {
            ""
        };
        let clear_key = if name == "user_lists" {
            "(SELECT sync_uuid FROM user_lists WHERE rowid = NEW.rowid)".to_string()
        } else {
            new_key.clone()
        };
        conn.execute(
            &format!(
                "CREATE TRIGGER sync_{name}_ai AFTER INSERT ON {name} BEGIN
                    {uuid_step}
                    UPDATE {name} SET sync_ts = {now} WHERE rowid = NEW.rowid AND sync_ts = 0;
                    DELETE FROM sync_tombstones WHERE tbl = '{name}' AND key = {clear_key};
                END",
                now = NOW_MS
            ),
            [],
        )?;

        // After update: stamp the row unless the statement set sync_ts itself (that is what the sync does)
        conn.execute(
            &format!(
                "CREATE TRIGGER sync_{name}_au AFTER UPDATE ON {name}
                 WHEN NEW.sync_ts = OLD.sync_ts AND NOT EXISTS (SELECT 1 FROM sync_applying) BEGIN
                    UPDATE {name} SET sync_ts = {now} WHERE rowid = NEW.rowid;
                END",
                now = NOW_MS
            ),
            [],
        )?;

        // After delete: remember the deletion so it can be sent to the other device
        conn.execute(
            &format!(
                "CREATE TRIGGER sync_{name}_ad AFTER DELETE ON {name}
                 WHEN {old_guard} BEGIN
                    INSERT OR REPLACE INTO sync_tombstones (tbl, key, deleted_ts)
                    VALUES ('{name}', {old_key}, {now});
                END",
                now = NOW_MS
            ),
            [],
        )?;
    }
    // Rows that existed before sync get ts 1 (not 0) so the insert trigger on the
    // other device keeps it instead of re-stamping them as brand new.
    // NEW.sync_ts != OLD.sync_ts here, so the update trigger does not fire.
    for t in tables() {
        conn.execute(&format!("UPDATE {} SET sync_ts = 1 WHERE sync_ts = 0", t.table), [])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn
    }

    fn ts(conn: &Connection, sql: &str) -> i64 {
        conn.query_row(sql, [], |r| r.get(0)).unwrap()
    }

    #[test]
    fn insert_update_delete_are_tracked() {
        let conn = db();
        conn.execute("INSERT INTO media_cache (media_id,title,media_type,synopsis_cached_json_data) VALUES (1,'a','movie','{}')", []).unwrap();
        conn.execute("INSERT INTO user_watchlist (media_id,status) VALUES (1,'to_watch')", []).unwrap();
        assert!(ts(&conn, "SELECT sync_ts FROM user_watchlist WHERE media_id=1") > 0);

        conn.execute("UPDATE user_watchlist SET sync_ts = 5 WHERE media_id=1", []).unwrap();
        assert_eq!(ts(&conn, "SELECT sync_ts FROM user_watchlist WHERE media_id=1"), 5, "explicit sync_ts must be kept");
        conn.execute("UPDATE user_watchlist SET status='watched' WHERE media_id=1", []).unwrap();
        assert!(ts(&conn, "SELECT sync_ts FROM user_watchlist WHERE media_id=1") > 5);

        conn.execute("DELETE FROM user_watchlist WHERE media_id=1", []).unwrap();
        assert_eq!(ts(&conn, "SELECT COUNT(*) FROM sync_tombstones WHERE tbl='user_watchlist' AND key='1'"), 1);
        conn.execute("INSERT INTO user_watchlist (media_id,status) VALUES (1,'watched')", []).unwrap();
        assert_eq!(ts(&conn, "SELECT COUNT(*) FROM sync_tombstones WHERE tbl='user_watchlist'"), 0, "re-adding clears tombstone");
    }

    #[test]
    fn lists_get_uuid_and_items_track() {
        let conn = db();
        conn.execute("INSERT INTO media_cache (media_id,title,media_type,synopsis_cached_json_data) VALUES (7,'b','tv','{}')", []).unwrap();
        conn.execute("INSERT INTO user_lists (name,created_at,updated_at) VALUES ('x','t','t')", []).unwrap();
        let uuid: String = conn.query_row("SELECT sync_uuid FROM user_lists", [], |r| r.get(0)).unwrap();
        assert_eq!(uuid.len(), 32);
        conn.execute("INSERT INTO list_items (list_id,media_id,added_at) VALUES (1,7,'t')", []).unwrap();
        conn.execute("DELETE FROM list_items WHERE media_id=7", []).unwrap();
        let k = format!("{}:7", uuid);
        let n: i64 = conn.query_row("SELECT COUNT(*) FROM sync_tombstones WHERE tbl='list_items' AND key=?1", [k], |r| r.get(0)).unwrap();
        assert_eq!(n, 1);
        // deleting a whole list must not fail
        conn.execute("DELETE FROM user_lists WHERE list_id=1", []).unwrap();
    }

    #[test]
    fn init_is_idempotent() {
        let conn = db();
        init_db(&conn).unwrap();
        init_db(&conn).unwrap();
    }
}
