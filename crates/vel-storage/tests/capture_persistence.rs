use serde::Deserialize;
use vel_core::PrivacyClass;
use vel_storage::{CaptureInsert, Storage};

#[derive(Deserialize)]
struct FamiliarFixture {
    version: u32,
    a: String,
    b: String,
    c: String,
    d: String,
}

struct DisposableStore(std::path::PathBuf);

impl Drop for DisposableStore {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).expect("remove synthetic store");
    }
}

// Storage-handle persistence only: this does not prove a full app restart.
#[tokio::test]
async fn capture_survives_storage_close_and_reopen() {
    let fixture: FamiliarFixture =
        serde_json::from_str(include_str!("fixtures/familiar_v1.json")).unwrap();
    assert_eq!(fixture.version, 1);
    assert!([&fixture.b, &fixture.c, &fixture.d]
        .iter()
        .all(|text| !text.is_empty()));
    let directory = std::env::temp_dir().join(format!("vel-v01-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&directory).unwrap();
    let store = DisposableStore(directory);
    let database = store.0.join("capture.sqlite");
    let path = database.to_str().unwrap();
    let source = "synthetic:familiar-v1:a";

    let first = Storage::connect(path).await.unwrap();
    first.migrate().await.unwrap();
    assert_eq!(first.capture_count().await.unwrap(), 0);
    let id = first
        .insert_capture(CaptureInsert {
            content_text: fixture.a.clone(),
            capture_type: "note".to_string(),
            source_device: Some(source.to_string()),
            privacy_class: PrivacyClass::Private,
        })
        .await
        .unwrap();
    assert_eq!(first.capture_count().await.unwrap(), 1);
    first.sql_pool().close().await;
    assert!(first.sql_pool().is_closed());
    drop(first);
    assert!(database.is_file());

    let reopened = Storage::connect(path).await.unwrap();
    assert_eq!(reopened.capture_count().await.unwrap(), 1);
    let captures = reopened.list_captures_recent(10, false).await.unwrap();
    let matches: Vec<_> = captures
        .iter()
        .filter(|capture| capture.content_text == fixture.a)
        .collect();
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].capture_id, id);
    assert_eq!(matches[0].content_text, fixture.a);
    assert_eq!(matches[0].source_device.as_deref(), Some(source));
    assert_eq!(matches[0].capture_type, "note");
    reopened.sql_pool().close().await;
    drop(reopened);
}
