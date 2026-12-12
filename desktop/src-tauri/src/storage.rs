use std::path::Path;
#[cfg(test)]
use std::sync::atomic::{AtomicU64, Ordering};

use rusqlite::{Connection, params};

use crate::devices::Device;

const INITIAL_MIGRATION: &str = include_str!("../migrations/0001_devices.sql");
const REMOVE_DEVICE_SELECTION_MIGRATION: &str =
    include_str!("../migrations/0002_remove_device_selection.sql");
#[cfg(test)]
static TEMP_DB_COUNTER: AtomicU64 = AtomicU64::new(0);

pub struct DeviceStore {
    connection: Connection,
}

impl DeviceStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, String> {
        let mut connection = Connection::open(path)
            .map_err(|error| format!("Could not open the HubDeck database: {error}"))?;
        connection
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS schema_migrations (\
                    version INTEGER PRIMARY KEY NOT NULL,\
                    applied_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP\
                );",
            )
            .map_err(|error| format!("Could not initialize the migration table: {error}"))?;

        apply_migration(&mut connection, 1, INITIAL_MIGRATION)?;
        apply_migration(&mut connection, 2, REMOVE_DEVICE_SELECTION_MIGRATION)?;

        Ok(Self { connection })
    }

    /// Saves observed identity and pairing fields without persisting live
    /// connection state or battery data, which would become stale.
    pub fn save_devices(&mut self, devices: &[Device]) -> Result<(), String> {
        let transaction = self
            .connection
            .transaction()
            .map_err(|error| format!("Could not begin saving devices: {error}"))?;
        for device in devices {
            let category = serde_json::to_string(&device.category)
                .map_err(|error| format!("Could not encode device category: {error}"))?;
            let transports = serde_json::to_string(&device.transports)
                .map_err(|error| format!("Could not encode device transports: {error}"))?;
            transaction
                .execute(
                    "INSERT INTO devices(id, name, category, transports_json, paired)
                     VALUES (?1, ?2, ?3, ?4, ?5)
                     ON CONFLICT(id) DO UPDATE SET
                       name = excluded.name,
                       category = excluded.category,
                       transports_json = excluded.transports_json,
                       paired = excluded.paired,
                       updated_at = CURRENT_TIMESTAMP",
                    params![
                        device.id.0,
                        device.name,
                        category,
                        transports,
                        device.paired
                    ],
                )
                .map_err(|error| format!("Could not save device {}: {error}", device.name))?;
        }
        transaction
            .commit()
            .map_err(|error| format!("Could not commit saved devices: {error}"))
    }

    #[cfg(test)]
    fn migration_applied(&self, version: i64) -> bool {
        self.connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = ?1)",
                [version],
                |row| row.get(0),
            )
            .expect("migration query should succeed")
    }
}

fn apply_migration(connection: &mut Connection, version: i64, sql: &str) -> Result<(), String> {
    let applied: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = ?1)",
            [version],
            |row| row.get(0),
        )
        .map_err(|error| format!("Could not read migration {version} state: {error}"))?;
    if applied {
        return Ok(());
    }

    let transaction = connection
        .transaction()
        .map_err(|error| format!("Could not begin migration {version}: {error}"))?;
    transaction
        .execute_batch(sql)
        .map_err(|error| format!("Could not apply migration {version}: {error}"))?;
    transaction
        .execute(
            "INSERT INTO schema_migrations(version) VALUES (?1)",
            [version],
        )
        .map_err(|error| format!("Could not record migration {version}: {error}"))?;
    transaction
        .commit()
        .map_err(|error| format!("Could not commit migration {version}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devices::{
        BluetoothTransport, ConnectionState, DeviceCategory, DeviceConnectionType, DeviceId,
        EndpointConnectionDiagnostics,
    };
    use std::collections::HashSet;
    use std::fs;

    struct TemporaryDatabase(std::path::PathBuf);

    impl TemporaryDatabase {
        fn new() -> Self {
            let serial = TEMP_DB_COUNTER.fetch_add(1, Ordering::Relaxed);
            Self(std::env::temp_dir().join(format!(
                "hubdeck-store-test-{}-{serial}.sqlite",
                std::process::id()
            )))
        }
    }

    impl Drop for TemporaryDatabase {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
            let _ = fs::remove_file(format!("{}-wal", self.0.display()));
            let _ = fs::remove_file(format!("{}-shm", self.0.display()));
        }
    }

    fn device(id: &str, name: &str) -> Device {
        Device {
            id: DeviceId(id.into()),
            name: name.into(),
            category: DeviceCategory::Audio,
            connection_type: DeviceConnectionType::Bluetooth,
            transports: vec![BluetoothTransport::BluetoothClassic],
            paired: true,
            connection_state: ConnectionState::Disconnected,
            connection_state_reason: None,
            connection_diagnostics: vec![EndpointConnectionDiagnostics {
                transport: BluetoothTransport::BluetoothClassic,
                bluetooth_device_connection_status: "not applicable".into(),
                bluetooth_le_device_connection_status: "not applicable".into(),
                is_connected: Some(false),
                pnp_node_connected: None,
            }],
            battery_percent: None,
        }
    }

    #[test]
    fn migrations_apply_once_and_are_safe_to_reopen() {
        let database = TemporaryDatabase::new();
        let first = DeviceStore::open(&database.0).unwrap();
        assert!(first.migration_applied(1));
        assert!(first.migration_applied(2));
        drop(first);

        let second = DeviceStore::open(&database.0).unwrap();
        assert!(second.migration_applied(1));
        let migration_count: i64 = second
            .connection
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(migration_count, 2);
    }

    #[test]
    fn migration_removes_existing_saved_selection_values() {
        let database = TemporaryDatabase::new();
        let connection = Connection::open(&database.0).unwrap();
        connection.execute_batch("CREATE TABLE schema_migrations (version INTEGER PRIMARY KEY NOT NULL, applied_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);").unwrap();
        connection.execute_batch(INITIAL_MIGRATION).unwrap();
        connection
            .execute("INSERT INTO schema_migrations(version) VALUES (1)", [])
            .unwrap();
        connection.execute("INSERT INTO devices(id, name, category, transports_json, paired, is_selected) VALUES ('device:test', 'Test', 'Audio', '[]', 1, 1)", []).unwrap();
        drop(connection);

        let migrated = DeviceStore::open(&database.0).unwrap();
        let mut statement = migrated
            .connection
            .prepare("PRAGMA table_info(devices)")
            .unwrap();
        let columns: HashSet<String> = statement
            .query_map([], |row| row.get(1))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert!(!columns.contains("is_selected"));
        assert!(migrated.migration_applied(2));
    }

    #[test]
    fn device_table_does_not_store_live_connection_or_battery_values() {
        let database = TemporaryDatabase::new();
        let store = DeviceStore::open(&database.0).unwrap();
        let mut statement = store
            .connection
            .prepare("PRAGMA table_info(devices)")
            .unwrap();
        let columns: HashSet<String> = statement
            .query_map([], |row| row.get(1))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();

        assert!(columns.contains("id"));
        assert!(!columns.contains("is_selected"));
        assert!(!columns.contains("connection_state"));
        assert!(!columns.contains("battery_percent"));
    }

    #[test]
    fn saves_device_metadata_across_reopen_and_refresh() {
        let database = TemporaryDatabase::new();
        let id = DeviceId("bluetooth-address:0123456789AB".into());
        {
            let mut store = DeviceStore::open(&database.0).unwrap();
            store.save_devices(&[device(&id.0, "Headphones")]).unwrap();
        }

        let mut reopened = DeviceStore::open(&database.0).unwrap();
        reopened
            .save_devices(&[device(&id.0, "Headphones renamed")])
            .unwrap();
        let saved_name: String = reopened
            .connection
            .query_row("SELECT name FROM devices WHERE id = ?1", [&id.0], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(saved_name, "Headphones renamed");
    }
}
