#[allow(unused_imports)]
use crate::prelude::*;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::time::{Duration, Instant};

// --- Wi-Fi sync between two devices (step 2) --- //
//
// Each device runs a small TCP server and announces itself with a UDP broadcast.
// Once two devices with the same pairing code find each other they keep one
// connection open. Every second each side sends the rows the other side does
// not have yet; for every single row the newest change wins (sync_ts, step 1).
// Deletions travel as tombstones, so a deleted item never comes back.

pub const SYNC_TCP_PORT: u16 = 47821;
pub const SYNC_UDP_PORT: u16 = 47822;
const APP_TAG: &str = "tvtime-sync";
const PROTOCOL_VERSION: u32 = 1;

// ======================= data layer =======================

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct RowChange {
    pub tbl: String,
    pub key: String,
    pub ts: i64,
    pub data: Map<String, Value>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TombstoneChange {
    pub tbl: String,
    pub key: String,
    pub ts: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct ChangeSet {
    pub rows: Vec<RowChange>,
    pub tombstones: Vec<TombstoneChange>,
    /// media_cache rows the receiver may be missing (inserted only if absent)
    pub media: Vec<Map<String, Value>>,
}

impl ChangeSet {
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty() && self.tombstones.is_empty()
    }
}

/// What we believe the peer already holds: (table, key) -> (ts, deleted)
pub type PeerView = HashMap<(String, String), (i64, bool)>;

struct TableSpec {
    name: &'static str,
    conflict: &'static str,
}

// Order matters: lists before their items when inserting.
const SYNC_TABLES: [TableSpec; 7] = [
    TableSpec { name: "user_lists", conflict: "sync_uuid" },
    TableSpec { name: "user_watchlist", conflict: "media_id" },
    TableSpec { name: "user_favorites", conflict: "media_id" },
    TableSpec { name: "user_downloads", conflict: "media_id" },
    TableSpec { name: "favorite_people", conflict: "person_id" },
    TableSpec { name: "watched_episodes", conflict: "media_id, season_number, episode_number" },
    TableSpec { name: "list_items", conflict: "list_id, media_id" },
];

fn spec(tbl: &str) -> Option<&'static TableSpec> {
    SYNC_TABLES.iter().find(|s| s.name == tbl)
}

fn sql_to_json(v: rusqlite::types::ValueRef<'_>) -> Value {
    use rusqlite::types::ValueRef;
    match v {
        ValueRef::Null | ValueRef::Blob(_) => Value::Null,
        ValueRef::Integer(i) => Value::from(i),
        ValueRef::Real(f) => serde_json::Number::from_f64(f).map(Value::Number).unwrap_or(Value::Null),
        ValueRef::Text(t) => Value::String(String::from_utf8_lossy(t).into_owned()),
    }
}

fn json_to_sql(v: &Value) -> rusqlite::types::Value {
    use rusqlite::types::Value as S;
    match v {
        Value::Null => S::Null,
        Value::Bool(b) => S::Integer(*b as i64),
        Value::Number(n) => match n.as_i64() {
            Some(i) => S::Integer(i),
            None => S::Real(n.as_f64().unwrap_or(0.0)),
        },
        Value::String(s) => S::Text(s.clone()),
        other => S::Text(other.to_string()),
    }
}

fn field(d: &Map<String, Value>, k: &str) -> Option<String> {
    match d.get(k)? {
        Value::Null => None,
        Value::String(s) => Some(s.clone()),
        other => Some(other.to_string()),
    }
}

/// Must produce exactly the same key as the triggers in sync_schema.rs
fn row_key(tbl: &str, d: &Map<String, Value>) -> Option<String> {
    match tbl {
        "user_lists" => field(d, "sync_uuid"),
        "list_items" => Some(format!("{}:{}", field(d, "list_uuid")?, field(d, "media_id")?)),
        "favorite_people" => field(d, "person_id"),
        "watched_episodes" => Some(format!(
            "{}:{}:{}",
            field(d, "media_id")?,
            field(d, "season_number")?,
            field(d, "episode_number")?
        )),
        _ => field(d, "media_id"),
    }
}

/// Stable text form used to break ties when two changes carry the same timestamp
fn canonical(d: &Map<String, Value>) -> String {
    let sorted: BTreeMap<&String, &Value> = d.iter().collect();
    serde_json::to_string(&sorted).unwrap_or_default()
}

fn table_columns(conn: &Connection, table: &str) -> rusqlite::Result<Vec<String>> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info(\"{}\")", table))?;
    let cols = stmt.query_map([], |r| r.get::<_, String>(1))?.collect::<Result<Vec<_>, _>>()?;
    Ok(cols)
}

fn read_rows(conn: &Connection) -> rusqlite::Result<Vec<RowChange>> {
    let mut out = Vec::new();
    for s in SYNC_TABLES.iter() {
        let sql = if s.name == "list_items" {
            "SELECT li.*, l.sync_uuid AS list_uuid FROM list_items li JOIN user_lists l ON l.list_id = li.list_id".to_string()
        } else {
            format!("SELECT * FROM {}", s.name)
        };
        let mut stmt = conn.prepare(&sql)?;
        let names: Vec<String> = stmt.column_names().iter().map(|c| c.to_string()).collect();
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let mut data = Map::new();
            for (i, n) in names.iter().enumerate() {
                data.insert(n.clone(), sql_to_json(row.get_ref(i)?));
            }
            let ts = data.remove("sync_ts").and_then(|v| v.as_i64()).unwrap_or(0);
            if s.name == "user_lists" || s.name == "list_items" {
                data.remove("list_id"); // local only, differs between devices
            }
            if let Some(key) = row_key(s.name, &data) {
                out.push(RowChange { tbl: s.name.to_string(), key, ts, data });
            }
        }
    }
    Ok(out)
}

fn read_tombstones(conn: &Connection) -> rusqlite::Result<Vec<TombstoneChange>> {
    let mut stmt = conn.prepare("SELECT tbl, key, deleted_ts FROM sync_tombstones")?;
    let v = stmt
        .query_map([], |r| Ok(TombstoneChange { tbl: r.get(0)?, key: r.get(1)?, ts: r.get(2)? }))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(v.into_iter().filter(|t| spec(&t.tbl).is_some()).collect())
}

/// Everything the peer does not have yet, according to `view`
pub fn diff_for_peer(conn: &Connection, view: &PeerView) -> Result<ChangeSet, String> {
    let rows: Vec<RowChange> = read_rows(conn)
        .map_err(|e| e.to_string())?
        .into_iter()
        .filter(|r| view.get(&(r.tbl.clone(), r.key.clone())) != Some(&(r.ts, false)))
        .collect();
    let tombstones: Vec<TombstoneChange> = read_tombstones(conn)
        .map_err(|e| e.to_string())?
        .into_iter()
        .filter(|t| view.get(&(t.tbl.clone(), t.key.clone())) != Some(&(t.ts, true)))
        .collect();

    // Send the cached TMDB info for every title referenced, so the item shows up on the other side
    let mut ids: Vec<i64> = rows.iter().filter_map(|r| r.data.get("media_id").and_then(|v| v.as_i64())).collect();
    ids.sort_unstable();
    ids.dedup();
    let mut media = Vec::new();
    if !ids.is_empty() {
        let mut stmt = conn.prepare("SELECT * FROM media_cache WHERE media_id = ?1").map_err(|e| e.to_string())?;
        let names: Vec<String> = stmt.column_names().iter().map(|c| c.to_string()).collect();
        for id in ids {
            let mut q = stmt.query(params![id]).map_err(|e| e.to_string())?;
            if let Some(row) = q.next().map_err(|e| e.to_string())? {
                let mut m = Map::new();
                for (i, n) in names.iter().enumerate() {
                    m.insert(n.clone(), sql_to_json(row.get_ref(i).map_err(|e| e.to_string())?));
                }
                media.push(m);
            }
        }
    }
    Ok(ChangeSet { rows, tombstones, media })
}

/// Remember that the peer now holds what we just sent
pub fn mark_sent(view: &mut PeerView, cs: &ChangeSet) {
    for r in &cs.rows {
        view.insert((r.tbl.clone(), r.key.clone()), (r.ts, false));
    }
    for t in &cs.tombstones {
        view.insert((t.tbl.clone(), t.key.clone()), (t.ts, true));
    }
}

fn list_id_for_uuid(conn: &Connection, uuid: &str) -> rusqlite::Result<Option<i64>> {
    conn.query_row("SELECT list_id FROM user_lists WHERE sync_uuid = ?1", params![uuid], |r| r.get(0))
        .optional()
}

fn upsert_row(conn: &Connection, s: &TableSpec, r: &RowChange) -> Result<bool, String> {
    let local_cols = table_columns(conn, s.name).map_err(|e| e.to_string())?;
    let mut cols: Vec<String> = Vec::new();
    let mut vals: Vec<rusqlite::types::Value> = Vec::new();
    for c in &local_cols {
        if c == "sync_ts" || c == "list_id" {
            continue;
        }
        if let Some(v) = r.data.get(c) {
            cols.push(c.clone());
            vals.push(json_to_sql(v));
        }
    }
    if s.name == "list_items" {
        let uuid = match field(&r.data, "list_uuid") {
            Some(u) => u,
            None => return Ok(false),
        };
        match list_id_for_uuid(conn, &uuid).map_err(|e| e.to_string())? {
            Some(id) => {
                cols.push("list_id".into());
                vals.push(rusqlite::types::Value::Integer(id));
            }
            None => return Ok(false), // list does not exist here (yet)
        }
    }
    cols.push("sync_ts".into());
    vals.push(rusqlite::types::Value::Integer(r.ts));

    let quoted: Vec<String> = cols.iter().map(|c| format!("\"{}\"", c)).collect();
    let placeholders: Vec<String> = (1..=cols.len()).map(|i| format!("?{}", i)).collect();
    let conflict_cols: Vec<&str> = s.conflict.split(',').map(|c| c.trim()).collect();
    let updates: Vec<String> = cols
        .iter()
        .filter(|c| !conflict_cols.contains(&c.as_str()))
        .map(|c| format!("\"{0}\" = excluded.\"{0}\"", c))
        .collect();
    let sql = format!(
        "INSERT INTO {} ({}) VALUES ({}) ON CONFLICT({}) DO UPDATE SET {}",
        s.name,
        quoted.join(", "),
        placeholders.join(", "),
        s.conflict,
        updates.join(", ")
    );
    match conn.execute(&sql, rusqlite::params_from_iter(vals.iter())) {
        Ok(_) => Ok(true),
        Err(e) => {
            eprintln!("sync: skipped {} {}: {}", s.name, r.key, e);
            Ok(false)
        }
    }
}

fn delete_row(conn: &Connection, tbl: &str, key: &str) -> rusqlite::Result<()> {
    match tbl {
        "user_lists" => {
            if let Some(id) = list_id_for_uuid(conn, key)? {
                conn.execute("DELETE FROM list_items WHERE list_id = ?1", params![id])?;
                conn.execute("DELETE FROM user_lists WHERE list_id = ?1", params![id])?;
            }
        }
        "list_items" => {
            if let Some((uuid, media)) = key.split_once(':') {
                if let (Some(id), Ok(m)) = (list_id_for_uuid(conn, uuid)?, media.parse::<i64>()) {
                    conn.execute("DELETE FROM list_items WHERE list_id = ?1 AND media_id = ?2", params![id, m])?;
                }
            }
        }
        "watched_episodes" => {
            let p: Vec<i64> = key.split(':').filter_map(|x| x.parse().ok()).collect();
            if p.len() == 3 {
                conn.execute(
                    "DELETE FROM watched_episodes WHERE media_id = ?1 AND season_number = ?2 AND episode_number = ?3",
                    params![p[0], p[1], p[2]],
                )?;
            }
        }
        "favorite_people" => {
            if let Ok(p) = key.parse::<i64>() {
                conn.execute("DELETE FROM favorite_people WHERE person_id = ?1", params![p])?;
            }
        }
        t if spec(t).is_some() => {
            if let Ok(m) = key.parse::<i64>() {
                conn.execute(&format!("DELETE FROM {} WHERE media_id = ?1", t), params![m])?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn set_tombstone(conn: &Connection, tbl: &str, key: &str, ts: i64) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO sync_tombstones (tbl, key, deleted_ts) VALUES (?1, ?2, ?3)",
        params![tbl, key, ts],
    )?;
    Ok(())
}

fn insert_media_if_missing(conn: &Connection, m: &Map<String, Value>) -> Result<(), String> {
    let local_cols = table_columns(conn, "media_cache").map_err(|e| e.to_string())?;
    let mut cols = Vec::new();
    let mut vals = Vec::new();
    for c in &local_cols {
        if let Some(v) = m.get(c) {
            cols.push(format!("\"{}\"", c));
            vals.push(json_to_sql(v));
        }
    }
    if cols.is_empty() {
        return Ok(());
    }
    let ph: Vec<String> = (1..=cols.len()).map(|i| format!("?{}", i)).collect();
    let sql = format!("INSERT OR IGNORE INTO media_cache ({}) VALUES ({})", cols.join(", "), ph.join(", "));
    if let Err(e) = conn.execute(&sql, rusqlite::params_from_iter(vals.iter())) {
        eprintln!("sync: skipped media row: {}", e);
    }
    Ok(())
}

/// Merge a change set from the peer. Returns true if anything visible changed.
pub fn apply_changes(conn: &mut Connection, cs: &ChangeSet, view: &mut PeerView) -> Result<bool, String> {
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute("INSERT INTO sync_applying (x) VALUES (1)", []).map_err(|e| e.to_string())?;
    for m in &cs.media {
        insert_media_if_missing(&tx, m)?;
    }

    let mut local_rows: HashMap<(String, String), (i64, String)> = read_rows(&tx)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|r| ((r.tbl, r.key), (r.ts, canonical(&r.data))))
        .collect();
    let mut local_tombs: HashMap<(String, String), i64> = read_tombstones(&tx)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|t| ((t.tbl, t.key), t.ts))
        .collect();

    let mut changed = false;

    // 1) rows, lists first
    for s in SYNC_TABLES.iter() {
        for r in cs.rows.iter().filter(|r| r.tbl == s.name) {
            if row_key(s.name, &r.data).as_deref() != Some(r.key.as_str()) {
                continue; // malformed
            }
            let k = (r.tbl.clone(), r.key.clone());
            let incoming = canonical(&r.data);
            let beats_row = match local_rows.get(&k) {
                Some((lts, ldata)) => r.ts > *lts || (r.ts == *lts && incoming > *ldata),
                None => true,
            };
            let beats_tomb = local_tombs.get(&k).map_or(true, |t| r.ts > *t);
            if beats_row && beats_tomb && upsert_row(&tx, s, r)? {
                changed = true;
                local_rows.insert(k.clone(), (r.ts, incoming));
                local_tombs.remove(&k);
            }
        }
    }

    // 2) deletions, items before their lists
    for s in SYNC_TABLES.iter().rev() {
        for t in cs.tombstones.iter().filter(|t| t.tbl == s.name) {
            let k = (t.tbl.clone(), t.key.clone());
            if let Some((lts, _)) = local_rows.get(&k) {
                // a deletion wins over a change with the same timestamp
                if t.ts >= *lts {
                    delete_row(&tx, &t.tbl, &t.key).map_err(|e| e.to_string())?;
                    set_tombstone(&tx, &t.tbl, &t.key, t.ts).map_err(|e| e.to_string())?;
                    local_rows.remove(&k);
                    local_tombs.insert(k, t.ts);
                    changed = true;
                }
            } else if local_tombs.get(&k).map_or(true, |lt| t.ts > *lt) {
                set_tombstone(&tx, &t.tbl, &t.key, t.ts).map_err(|e| e.to_string())?;
                local_tombs.insert(k, t.ts);
            }
        }
    }
    tx.execute("DELETE FROM sync_applying", []).map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;

    // Whatever now matches the peer's version (same timestamp AND same content)
    // does not need to be sent back
    let rows_now: HashMap<(String, String), (i64, String)> = read_rows(conn)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|r| ((r.tbl, r.key), (r.ts, canonical(&r.data))))
        .collect();
    let tombs_now: HashMap<(String, String), i64> = read_tombstones(conn)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|t| ((t.tbl, t.key), t.ts))
        .collect();
    for r in &cs.rows {
        let k = (r.tbl.clone(), r.key.clone());
        if rows_now.get(&k) == Some(&(r.ts, canonical(&r.data))) {
            view.insert(k, (r.ts, false));
        }
    }
    for t in &cs.tombstones {
        let k = (t.tbl.clone(), t.key.clone());
        if !rows_now.contains_key(&k) && tombs_now.get(&k) == Some(&t.ts) {
            view.insert(k, (t.ts, true));
        }
    }
    Ok(changed)
}

// ======================= settings =======================

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct KnownPeer {
    pub id: String,
    pub name: String,
    pub addr: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SyncSettings {
    pub enabled: bool,
    pub device_id: String,
    pub device_name: String,
    /// Both devices must use the same code
    pub code: String,
    #[serde(default)]
    pub known_peers: Vec<KnownPeer>,
}

fn random_u64() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0),
    );
    h.finish()
}

fn new_device_id() -> String {
    format!("{:016x}{:016x}", random_u64(), random_u64())
}

fn settings_path() -> std::path::PathBuf {
    get_app_data_dir().join("sync-settings.json")
}

fn save_settings(s: &SyncSettings) {
    if let Ok(json) = serde_json::to_string_pretty(s) {
        let _ = std::fs::write(settings_path(), json);
    }
}

fn load_settings() -> SyncSettings {
    if let Some(s) = std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|t| serde_json::from_str::<SyncSettings>(&t).ok())
    {
        return s;
    }
    let s = SyncSettings {
        enabled: true,
        device_id: new_device_id(),
        device_name: if cfg!(target_os = "android") {
            "Android phone".into()
        } else {
            std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Device".into())
        },
        code: format!("{:06}", random_u64() % 1_000_000),
        known_peers: Vec::new(),
    };
    save_settings(&s);
    s
}

// ======================= runtime =======================

#[derive(Serialize, Clone, Debug)]
pub struct PeerInfo {
    pub id: String,
    pub name: String,
    pub addr: String,
    pub connected_at: String,
    pub last_sync: Option<String>,
}

#[derive(Clone)]
pub struct SyncCtx {
    pub db: Arc<Mutex<Connection>>,
    pub settings: Arc<std::sync::Mutex<SyncSettings>>,
    pub peers: Arc<std::sync::Mutex<HashMap<String, PeerInfo>>>,
    pub connecting: Arc<std::sync::Mutex<HashSet<String>>>,
    pub on_applied: Arc<dyn Fn() + Send + Sync>,
    /// false in tests: never write sync-settings.json
    pub persist: bool,
}

static CTX: OnceLock<SyncCtx> = OnceLock::new();

#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Msg {
    Hello { app: String, v: u32, id: String, name: String, code: String },
    Changes { changes: ChangeSet },
    Ping,
}

fn now_text() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

async fn send_msg(wr: &mut tokio::net::tcp::OwnedWriteHalf, msg: &Msg) -> Result<(), String> {
    let mut line = serde_json::to_string(msg).map_err(|e| e.to_string())?;
    line.push('\n');
    wr.write_all(line.as_bytes()).await.map_err(|e| e.to_string())
}

struct PeerGuard {
    peers: Arc<std::sync::Mutex<HashMap<String, PeerInfo>>>,
    id: String,
}
impl Drop for PeerGuard {
    fn drop(&mut self) {
        if let Ok(mut p) = self.peers.lock() {
            p.remove(&self.id);
        }
    }
}

/// One connection with one peer, from handshake until it closes
pub async fn run_session(ctx: SyncCtx, stream: TcpStream, remote_ip: String) -> Result<(), String> {
    let _ = stream.set_nodelay(true);
    let (rd, mut wr) = stream.into_split();
    let mut lines = BufReader::new(rd).lines();

    let me = ctx.settings.lock().map_err(|e| e.to_string())?.clone();
    send_msg(
        &mut wr,
        &Msg::Hello { app: APP_TAG.into(), v: PROTOCOL_VERSION, id: me.device_id.clone(), name: me.device_name.clone(), code: me.code.clone() },
    )
    .await?;

    let first = tokio::time::timeout(Duration::from_secs(10), lines.next_line())
        .await
        .map_err(|_| "handshake timeout".to_string())?
        .map_err(|e| e.to_string())?
        .ok_or("closed during handshake")?;
    let (peer_id, peer_name) = match serde_json::from_str::<Msg>(&first).map_err(|e| e.to_string())? {
        Msg::Hello { app, v, id, name, code } => {
            if app != APP_TAG || v != PROTOCOL_VERSION {
                return Err("incompatible peer".into());
            }
            if code != me.code {
                return Err(format!("pairing code mismatch from {}", name));
            }
            if id == me.device_id {
                return Err("connected to myself".into());
            }
            (id, name)
        }
        _ => return Err("expected hello".into()),
    };

    {
        let mut peers = ctx.peers.lock().map_err(|e| e.to_string())?;
        if peers.contains_key(&peer_id) {
            return Err("already connected".into());
        }
        peers.insert(
            peer_id.clone(),
            PeerInfo { id: peer_id.clone(), name: peer_name.clone(), addr: remote_ip.clone(), connected_at: now_text(), last_sync: None },
        );
    }
    let _guard = PeerGuard { peers: ctx.peers.clone(), id: peer_id.clone() };
    println!("sync: connected to {} ({})", peer_name, remote_ip);

    if ctx.persist {
        let mut s = ctx.settings.lock().map_err(|e| e.to_string())?;
        let kp = KnownPeer { id: peer_id.clone(), name: peer_name.clone(), addr: format!("{}:{}", remote_ip, SYNC_TCP_PORT) };
        if !s.known_peers.contains(&kp) {
            s.known_peers.retain(|p| p.id != kp.id);
            s.known_peers.push(kp);
            save_settings(&s);
        }
    }

    let mut view = PeerView::new();
    let mut tick = tokio::time::interval(Duration::from_millis(1000));
    let mut ping = tokio::time::interval(Duration::from_secs(5));
    let mut last_recv = Instant::now();

    let result: Result<(), String> = loop {
        tokio::select! {
            line = lines.next_line() => {
                let line = match line {
                    Ok(Some(l)) => l,
                    Ok(None) => break Ok(()),
                    Err(e) => break Err(e.to_string()),
                };
                last_recv = Instant::now();
                match serde_json::from_str::<Msg>(&line) {
                    Ok(Msg::Changes { changes }) => {
                        let changed = {
                            let mut conn = ctx.db.lock().await;
                            apply_changes(&mut conn, &changes, &mut view)
                        };
                        match changed {
                            Ok(true) => (ctx.on_applied)(),
                            Ok(false) => {}
                            Err(e) => eprintln!("sync: apply failed: {}", e),
                        }
                        if let Ok(mut p) = ctx.peers.lock() {
                            if let Some(info) = p.get_mut(&peer_id) { info.last_sync = Some(now_text()); }
                        }
                    }
                    Ok(_) => {}
                    Err(e) => eprintln!("sync: bad message: {}", e),
                }
            }
            _ = tick.tick() => {
                if !ctx.settings.lock().map(|s| s.enabled).unwrap_or(false) {
                    break Ok(());
                }
                let cs = {
                    let conn = ctx.db.lock().await;
                    diff_for_peer(&conn, &view)
                };
                match cs {
                    Ok(cs) if !cs.is_empty() => {
                        if let Err(e) = send_msg(&mut wr, &Msg::Changes { changes: cs.clone() }).await {
                            break Err(e);
                        }
                        mark_sent(&mut view, &cs);
                    }
                    Ok(_) => {}
                    Err(e) => eprintln!("sync: diff failed: {}", e),
                }
            }
            _ = ping.tick() => {
                if last_recv.elapsed() > Duration::from_secs(20) {
                    break Err("peer timed out".into());
                }
                if let Err(e) = send_msg(&mut wr, &Msg::Ping).await {
                    break Err(e);
                }
            }
        }
    };
    println!("sync: disconnected from {}", peer_name);
    result
}

pub async fn connect_to(ctx: SyncCtx, addr: String) {
    {
        let mut c = match ctx.connecting.lock() { Ok(c) => c, Err(_) => return };
        if !c.insert(addr.clone()) {
            return; // already trying
        }
    }
    let res = tokio::time::timeout(Duration::from_secs(3), TcpStream::connect(&addr)).await;
    if let Ok(mut c) = ctx.connecting.lock() {
        c.remove(&addr);
    }
    if let Ok(Ok(stream)) = res {
        let ip = stream.peer_addr().map(|a| a.ip().to_string()).unwrap_or_default();
        if let Err(e) = run_session(ctx, stream, ip).await {
            eprintln!("sync: {}", e);
        }
    }
}

fn is_connected(ctx: &SyncCtx, id: &str) -> bool {
    ctx.peers.lock().map(|p| p.contains_key(id)).unwrap_or(false)
}

#[derive(Serialize, Deserialize)]
struct Beacon {
    app: String,
    v: u32,
    id: String,
    port: u16,
}

async fn discovery_loop(ctx: SyncCtx) {
    let sock = match UdpSocket::bind(("0.0.0.0", SYNC_UDP_PORT)).await {
        Ok(s) => s,
        Err(e) => {
            eprintln!("sync: discovery disabled ({})", e);
            return;
        }
    };
    let _ = sock.set_broadcast(true);
    let mut announce = tokio::time::interval(Duration::from_secs(3));
    let mut first_seen: HashMap<String, Instant> = HashMap::new();
    let mut buf = [0u8; 1024];
    loop {
        tokio::select! {
            _ = announce.tick() => {
                let s = match ctx.settings.lock() { Ok(s) => s.clone(), Err(_) => continue };
                if !s.enabled { continue; }
                let b = Beacon { app: APP_TAG.into(), v: PROTOCOL_VERSION, id: s.device_id, port: SYNC_TCP_PORT };
                if let Ok(bytes) = serde_json::to_vec(&b) {
                    let _ = sock.send_to(&bytes, ("255.255.255.255", SYNC_UDP_PORT)).await;
                }
            }
            r = sock.recv_from(&mut buf) => {
                let (n, from) = match r { Ok(x) => x, Err(_) => continue };
                let b: Beacon = match serde_json::from_slice(&buf[..n]) { Ok(b) => b, Err(_) => continue };
                let s = match ctx.settings.lock() { Ok(s) => s.clone(), Err(_) => continue };
                if b.app != APP_TAG || b.v != PROTOCOL_VERSION || b.id == s.device_id || !s.enabled {
                    continue;
                }
                if is_connected(&ctx, &b.id) {
                    first_seen.remove(&b.id);
                    continue;
                }
                let seen = *first_seen.entry(b.id.clone()).or_insert_with(Instant::now);
                // The device with the smaller id dials; the other one steps in only if that has not happened after 10 s
                if s.device_id < b.id || seen.elapsed() > Duration::from_secs(10) {
                    let addr = format!("{}:{}", from.ip(), b.port);
                    tauri::async_runtime::spawn(connect_to(ctx.clone(), addr));
                }
            }
        }
    }
}

async fn known_peers_loop(ctx: SyncCtx) {
    let mut tick = tokio::time::interval(Duration::from_secs(10));
    loop {
        tick.tick().await;
        let s = match ctx.settings.lock() { Ok(s) => s.clone(), Err(_) => continue };
        if !s.enabled {
            continue;
        }
        for p in s.known_peers {
            if s.device_id < p.id && !is_connected(&ctx, &p.id) {
                tauri::async_runtime::spawn(connect_to(ctx.clone(), p.addr.clone()));
            }
        }
    }
}

async fn listen_loop(ctx: SyncCtx) {
    let listener = match TcpListener::bind(("0.0.0.0", SYNC_TCP_PORT)).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("sync: cannot listen on port {} ({})", SYNC_TCP_PORT, e);
            return;
        }
    };
    loop {
        if let Ok((stream, addr)) = listener.accept().await {
            if !ctx.settings.lock().map(|s| s.enabled).unwrap_or(false) {
                continue;
            }
            let ctx2 = ctx.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = run_session(ctx2, stream, addr.ip().to_string()).await {
                    eprintln!("sync: {}", e);
                }
            });
        }
    }
}

pub fn start_sync(app: tauri::AppHandle, db: Arc<Mutex<Connection>>) {
    use tauri::Emitter;
    let ctx = SyncCtx {
        db,
        settings: Arc::new(std::sync::Mutex::new(load_settings())),
        peers: Arc::new(std::sync::Mutex::new(HashMap::new())),
        connecting: Arc::new(std::sync::Mutex::new(HashSet::new())),
        on_applied: Arc::new(move || {
            let _ = app.emit("sync-applied", ());
        }),
        persist: true,
    };
    if CTX.set(ctx.clone()).is_err() {
        return;
    }
    tauri::async_runtime::spawn(listen_loop(ctx.clone()));
    tauri::async_runtime::spawn(discovery_loop(ctx.clone()));
    tauri::async_runtime::spawn(known_peers_loop(ctx));
}

// ======================= commands =======================

#[derive(Serialize)]
pub struct SyncStatus {
    pub enabled: bool,
    pub device_id: String,
    pub device_name: String,
    pub code: String,
    pub port: u16,
    pub peers: Vec<PeerInfo>,
    pub known_peers: Vec<KnownPeer>,
}

#[tauri::command]
pub fn get_sync_status() -> Result<SyncStatus, String> {
    let ctx = CTX.get().ok_or("sync not started")?;
    let s = ctx.settings.lock().map_err(|e| e.to_string())?.clone();
    let peers = ctx.peers.lock().map_err(|e| e.to_string())?.values().cloned().collect();
    Ok(SyncStatus {
        enabled: s.enabled,
        device_id: s.device_id,
        device_name: s.device_name,
        code: s.code,
        port: SYNC_TCP_PORT,
        peers,
        known_peers: s.known_peers,
    })
}

#[tauri::command]
pub fn update_sync_settings(
    enabled: Option<bool>,
    code: Option<String>,
    device_name: Option<String>,
) -> Result<SyncStatus, String> {
    let ctx = CTX.get().ok_or("sync not started")?;
    {
        let mut s = ctx.settings.lock().map_err(|e| e.to_string())?;
        if let Some(e) = enabled {
            s.enabled = e;
        }
        if let Some(c) = code {
            let c = c.trim().to_string();
            if c.len() < 4 {
                return Err("Pairing code must be at least 4 characters".into());
            }
            s.code = c;
        }
        if let Some(n) = device_name {
            if !n.trim().is_empty() {
                s.device_name = n.trim().to_string();
            }
        }
        save_settings(&s);
    }
    get_sync_status()
}

/// Connect by hand, e.g. "192.168.1.20" (useful when the network blocks broadcasts)
#[tauri::command]
pub fn sync_connect(addr: String) -> Result<(), String> {
    let ctx = CTX.get().ok_or("sync not started")?.clone();
    let addr = addr.trim().to_string();
    let addr = if addr.contains(':') { addr } else { format!("{}:{}", addr, SYNC_TCP_PORT) };
    tauri::async_runtime::spawn(connect_to(ctx, addr));
    Ok(())
}

// ======================= tests =======================

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn
    }

    fn add_media(c: &Connection, id: i64) {
        c.execute(
            "INSERT INTO media_cache (media_id,title,media_type,synopsis_cached_json_data) VALUES (?1,'t','movie','{}')",
            params![id],
        )
        .unwrap();
    }

    /// Run one full exchange in both directions
    fn sync(a: &mut Connection, va: &mut PeerView, b: &mut Connection, vb: &mut PeerView) {
        for _ in 0..3 {
            let ab = diff_for_peer(a, va).unwrap();
            mark_sent(va, &ab);
            apply_changes(b, &ab, vb).unwrap();
            let ba = diff_for_peer(b, vb).unwrap();
            mark_sent(vb, &ba);
            apply_changes(a, &ba, va).unwrap();
        }
    }

    fn q(c: &Connection, sql: &str) -> Option<String> {
        c.query_row(sql, [], |r| r.get::<_, String>(0)).optional().unwrap()
    }
    fn n(c: &Connection, sql: &str) -> i64 {
        c.query_row(sql, [], |r| r.get(0)).unwrap()
    }

    #[test]
    fn new_item_and_media_cache_travel() {
        let (mut a, mut b) = (db(), db());
        let (mut va, mut vb) = (PeerView::new(), PeerView::new());
        add_media(&a, 10);
        a.execute("INSERT INTO user_watchlist (media_id,status) VALUES (10,'watched')", []).unwrap();
        sync(&mut a, &mut va, &mut b, &mut vb);
        assert_eq!(q(&b, "SELECT status FROM user_watchlist WHERE media_id=10").as_deref(), Some("watched"));
        assert_eq!(n(&b, "SELECT COUNT(*) FROM media_cache WHERE media_id=10"), 1);
        // nothing left to send either way
        assert!(diff_for_peer(&a, &va).unwrap().is_empty());
        assert!(diff_for_peer(&b, &vb).unwrap().is_empty());
    }

    #[test]
    fn newest_change_wins_both_directions() {
        let (mut a, mut b) = (db(), db());
        let (mut va, mut vb) = (PeerView::new(), PeerView::new());
        add_media(&a, 1);
        a.execute("INSERT INTO user_watchlist (media_id,status) VALUES (1,'to_watch')", []).unwrap();
        sync(&mut a, &mut va, &mut b, &mut vb);
        // offline edits: A older, B newer
        a.execute("UPDATE user_watchlist SET status='watched', sync_ts=5000000000000 WHERE media_id=1", []).unwrap();
        b.execute("UPDATE user_watchlist SET status='dropped', sync_ts=6000000000000 WHERE media_id=1", []).unwrap();
        sync(&mut a, &mut va, &mut b, &mut vb);
        assert_eq!(q(&a, "SELECT status FROM user_watchlist WHERE media_id=1").as_deref(), Some("dropped"));
        assert_eq!(q(&b, "SELECT status FROM user_watchlist WHERE media_id=1").as_deref(), Some("dropped"));
    }

    #[test]
    fn same_timestamp_conflict_converges() {
        let (mut a, mut b) = (db(), db());
        let (mut va, mut vb) = (PeerView::new(), PeerView::new());
        add_media(&a, 1);
        add_media(&b, 1);
        a.execute("INSERT INTO user_watchlist (media_id,status,sync_ts) VALUES (1,'aaa',7)", []).unwrap();
        b.execute("INSERT INTO user_watchlist (media_id,status,sync_ts) VALUES (1,'zzz',7)", []).unwrap();
        sync(&mut a, &mut va, &mut b, &mut vb);
        let sa = q(&a, "SELECT status FROM user_watchlist WHERE media_id=1");
        let sb = q(&b, "SELECT status FROM user_watchlist WHERE media_id=1");
        assert_eq!(sa, sb);
    }

    #[test]
    fn deletion_travels_and_does_not_come_back() {
        let (mut a, mut b) = (db(), db());
        let (mut va, mut vb) = (PeerView::new(), PeerView::new());
        add_media(&a, 3);
        a.execute("INSERT INTO user_favorites (media_id,added_at) VALUES (3,'x')", []).unwrap();
        sync(&mut a, &mut va, &mut b, &mut vb);
        assert_eq!(n(&b, "SELECT COUNT(*) FROM user_favorites"), 1);
        b.execute("DELETE FROM user_favorites WHERE media_id=3", []).unwrap();
        sync(&mut a, &mut va, &mut b, &mut vb);
        assert_eq!(n(&a, "SELECT COUNT(*) FROM user_favorites"), 0);
        assert_eq!(n(&b, "SELECT COUNT(*) FROM user_favorites"), 0);
        // re-adding later wins over the old deletion
        a.execute("INSERT INTO user_favorites (media_id,added_at) VALUES (3,'y')", []).unwrap();
        sync(&mut a, &mut va, &mut b, &mut vb);
        assert_eq!(n(&b, "SELECT COUNT(*) FROM user_favorites"), 1);
    }

    #[test]
    fn favorite_people_sync_and_delete() {
        let (mut a, mut b) = (db(), db());
        let (mut va, mut vb) = (PeerView::new(), PeerView::new());
        a.execute("INSERT INTO favorite_people (person_id,name,profile_path,added_at) VALUES (287,'Brad Pitt','/p.jpg','t')", []).unwrap();
        sync(&mut a, &mut va, &mut b, &mut vb);
        assert_eq!(q(&b, "SELECT name FROM favorite_people WHERE person_id=287").as_deref(), Some("Brad Pitt"));
        // the "reviewed up to here" mark travels too
        a.execute("UPDATE favorite_people SET reviewed_at='r', reviewed_keys='[\"movie-1\"]' WHERE person_id=287", []).unwrap();
        sync(&mut a, &mut va, &mut b, &mut vb);
        assert_eq!(q(&b, "SELECT reviewed_keys FROM favorite_people WHERE person_id=287").as_deref(), Some("[\"movie-1\"]"));
        b.execute("DELETE FROM favorite_people WHERE person_id=287", []).unwrap();
        sync(&mut a, &mut va, &mut b, &mut vb);
        assert_eq!(n(&a, "SELECT COUNT(*) FROM favorite_people"), 0);
        assert_eq!(n(&b, "SELECT COUNT(*) FROM favorite_people"), 0);
    }

    #[test]
    fn episodes_from_both_sides_merge() {
        let (mut a, mut b) = (db(), db());
        let (mut va, mut vb) = (PeerView::new(), PeerView::new());
        add_media(&a, 9);
        add_media(&b, 9);
        a.execute("INSERT INTO watched_episodes VALUES (9,1,1,'t',0)", []).unwrap();
        a.execute("INSERT INTO watched_episodes VALUES (9,1,2,'t',0)", []).unwrap();
        b.execute("INSERT INTO watched_episodes VALUES (9,1,2,'t',0)", []).unwrap();
        b.execute("INSERT INTO watched_episodes VALUES (9,1,3,'t',0)", []).unwrap();
        sync(&mut a, &mut va, &mut b, &mut vb);
        assert_eq!(n(&a, "SELECT COUNT(*) FROM watched_episodes"), 3);
        assert_eq!(n(&b, "SELECT COUNT(*) FROM watched_episodes"), 3);
    }

    #[test]
    fn lists_map_by_uuid_and_list_delete_travels() {
        let (mut a, mut b) = (db(), db());
        let (mut va, mut vb) = (PeerView::new(), PeerView::new());
        add_media(&a, 5);
        // B already has a different list using list_id 1
        b.execute("INSERT INTO user_lists (name,created_at,updated_at) VALUES ('B own','t','t')", []).unwrap();
        a.execute("INSERT INTO user_lists (name,created_at,updated_at) VALUES ('Fav shows','t','t')", []).unwrap();
        a.execute("INSERT INTO list_items (list_id,media_id,added_at) VALUES (1,5,'t')", []).unwrap();
        sync(&mut a, &mut va, &mut b, &mut vb);
        assert_eq!(n(&b, "SELECT COUNT(*) FROM user_lists"), 2);
        assert_eq!(n(&a, "SELECT COUNT(*) FROM user_lists"), 2);
        assert_eq!(
            n(&b, "SELECT COUNT(*) FROM list_items li JOIN user_lists l ON l.list_id=li.list_id WHERE l.name='Fav shows' AND li.media_id=5"),
            1
        );
        assert_eq!(n(&b, "SELECT COUNT(*) FROM list_items li JOIN user_lists l ON l.list_id=li.list_id WHERE l.name='B own'"), 0);
        // rename on B, then delete the list on A
        b.execute("UPDATE user_lists SET name='Renamed' WHERE name='Fav shows'", []).unwrap();
        sync(&mut a, &mut va, &mut b, &mut vb);
        assert_eq!(n(&a, "SELECT COUNT(*) FROM user_lists WHERE name='Renamed'"), 1);
        let id: i64 = a.query_row("SELECT list_id FROM user_lists WHERE name='Renamed'", [], |r| r.get(0)).unwrap();
        a.execute("DELETE FROM list_items WHERE list_id=?1", params![id]).unwrap();
        a.execute("DELETE FROM user_lists WHERE list_id=?1", params![id]).unwrap();
        sync(&mut a, &mut va, &mut b, &mut vb);
        assert_eq!(n(&b, "SELECT COUNT(*) FROM user_lists"), 1);
        assert_eq!(n(&b, "SELECT COUNT(*) FROM list_items"), 0);
    }

    #[test]
    fn same_list_item_added_on_both_sides_once() {
        let (mut a, mut b) = (db(), db());
        let (mut va, mut vb) = (PeerView::new(), PeerView::new());
        add_media(&a, 5);
        add_media(&b, 5);
        a.execute("INSERT INTO user_lists (name,created_at,updated_at) VALUES ('L','t','t')", []).unwrap();
        sync(&mut a, &mut va, &mut b, &mut vb);
        let ida: i64 = a.query_row("SELECT list_id FROM user_lists", [], |r| r.get(0)).unwrap();
        let idb: i64 = b.query_row("SELECT list_id FROM user_lists", [], |r| r.get(0)).unwrap();
        a.execute("INSERT INTO list_items (list_id,media_id,added_at) VALUES (?1,5,'a')", params![ida]).unwrap();
        b.execute("INSERT INTO list_items (list_id,media_id,added_at) VALUES (?1,5,'b')", params![idb]).unwrap();
        sync(&mut a, &mut va, &mut b, &mut vb);
        assert_eq!(n(&a, "SELECT COUNT(*) FROM list_items"), 1);
        assert_eq!(n(&b, "SELECT COUNT(*) FROM list_items"), 1);
        assert_eq!(q(&a, "SELECT added_at FROM list_items"), q(&b, "SELECT added_at FROM list_items"));
    }

    fn test_ctx(db: Connection, id: &str) -> (SyncCtx, Arc<std::sync::atomic::AtomicUsize>) {
        let hits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let h = hits.clone();
        let ctx = SyncCtx {
            db: Arc::new(Mutex::new(db)),
            settings: Arc::new(std::sync::Mutex::new(SyncSettings {
                enabled: true,
                device_id: id.into(),
                device_name: id.into(),
                code: "123456".into(),
                known_peers: vec![],
            })),
            peers: Arc::new(std::sync::Mutex::new(HashMap::new())),
            connecting: Arc::new(std::sync::Mutex::new(HashSet::new())),
            on_applied: Arc::new(move || {
                h.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }),
            persist: false,
        };
        (ctx, hits)
    }

    async fn wait_for(ctx: &SyncCtx, sql: &str, want: i64) -> bool {
        for _ in 0..50 {
            let got: i64 = ctx.db.lock().await.query_row(sql, [], |r| r.get(0)).unwrap();
            if got == want {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        false
    }

    #[tokio::test]
    async fn live_sync_over_tcp() {
        let a_db = db();
        add_media(&a_db, 42);
        a_db.execute("INSERT INTO user_watchlist (media_id,status) VALUES (42,'to_watch')", []).unwrap();
        let (a, a_hits) = test_ctx(a_db, "aaaa");
        let (b, b_hits) = test_ctx(db(), "bbbb");

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let b2 = b.clone();
        tokio::spawn(async move {
            let (s, _) = listener.accept().await.unwrap();
            let _ = run_session(b2, s, "127.0.0.1".into()).await;
        });
        let stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        let a2 = a.clone();
        tokio::spawn(async move {
            let _ = run_session(a2, stream, "127.0.0.1".into()).await;
        });

        // initial state reaches B
        assert!(wait_for(&b, "SELECT COUNT(*) FROM user_watchlist WHERE media_id=42", 1).await);
        assert!(b_hits.load(std::sync::atomic::Ordering::SeqCst) >= 1);
        // live change on B reaches A
        b.db.lock().await.execute("UPDATE user_watchlist SET status='watched' WHERE media_id=42", []).unwrap();
        assert!(wait_for(&a, "SELECT COUNT(*) FROM user_watchlist WHERE media_id=42 AND status='watched'", 1).await);
        assert!(a_hits.load(std::sync::atomic::Ordering::SeqCst) >= 1);
        // live delete on A reaches B
        a.db.lock().await.execute("DELETE FROM user_watchlist WHERE media_id=42", []).unwrap();
        assert!(wait_for(&b, "SELECT COUNT(*) FROM user_watchlist", 0).await);
        assert_eq!(a.peers.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn wrong_code_is_rejected() {
        let (a, _) = test_ctx(db(), "aaaa");
        let (b, _) = test_ctx(db(), "bbbb");
        b.settings.lock().unwrap().code = "999999".into();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let b2 = b.clone();
        let server = tokio::spawn(async move {
            let (s, _) = listener.accept().await.unwrap();
            run_session(b2, s, "127.0.0.1".into()).await
        });
        let stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        let client = run_session(a.clone(), stream, "127.0.0.1".into()).await;
        assert!(client.is_err());
        assert!(server.await.unwrap().is_err());
        assert!(a.peers.lock().unwrap().is_empty());
    }
}
