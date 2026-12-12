//! Exact-preimage, editor-owned transactions for external clients. This module
//! does not execute agents, save files, or decide whether a change is approved.

use std::{collections::HashSet, fs::OpenOptions, io::Read, path::PathBuf};

use helix_core::{editor_config::EditorConfig, Tendril, Transaction};
use helix_view::{
    document::from_reader,
    editor::{Action, CompleteAction},
    extension::document_id_to_usize,
    Document, DocumentId, Editor, View, ViewId,
};
use serde::{Deserialize, Serialize};
use steel::{
    rvals::{FromSteelVal, SteelString},
    steel_vm::{builtin::BuiltInModule, register_fn::RegisterFn},
    SteelVal,
};

use super::{Context, CTX};

const MAX_JSON_BYTES: usize = 32 * 1024 * 1024;
const MAX_DOCUMENT_BYTES: usize = 8 * 1024 * 1024;
const MAX_SNAPSHOT_BYTES: usize = 16 * 1024 * 1024;
const MAX_DOCUMENTS: usize = 64;
const MAX_EDITS: usize = 8192;

pub(super) fn register(module: &mut BuiltInModule) {
    module
        .register_fn_with_ctx(CTX, "editor-document-snapshot-json", document_snapshot_json)
        .register_fn_with_ctx(CTX, "editor-snapshots-json", snapshots_json)
        .register_fn_with_ctx(CTX, "editor-apply-edits-json", apply_edits_json);
}

#[derive(Serialize)]
struct Snapshot<'a> {
    id: usize,
    path: Option<&'a str>,
    version: i32,
    text: String,
    anchor: usize,
    selection: SnapshotSelection,
    language: Option<&'a str>,
}

#[derive(Serialize)]
struct SnapshotSelection {
    start: usize,
    end: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ApplyRequest {
    documents: Vec<ApplyDocument>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ApplyDocument {
    id: Option<usize>,
    path: Option<String>,
    version: Option<i32>,
    text: String,
    edits: Vec<TextEdit>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TextEdit {
    start: usize,
    end: usize,
    text: String,
}

#[derive(Serialize)]
struct AppliedDocument {
    id: usize,
    version: i32,
}

#[derive(Serialize)]
struct ApplyResponse {
    ok: bool,
    documents: Vec<AppliedDocument>,
}

fn error_json(error: impl std::fmt::Display) -> String {
    serde_json::json!({"ok": false, "error": error.to_string()}).to_string()
}

fn encode<T: Serialize>(result: Result<T, String>) -> String {
    match result {
        Ok(value) => match serde_json::to_string(&value) {
            Ok(json) if json.len() <= MAX_JSON_BYTES => json,
            Ok(_) => error_json("JSON result exceeds 32 MiB"),
            Err(error) => error_json(error),
        },
        Err(error) => error_json(error),
    }
}

fn check_completion(editor: &Editor) -> Result<(), String> {
    if matches!(
        editor.last_completion,
        Some(CompleteAction::Selected { .. })
    ) {
        return Err(
            "Dismiss the active completion preview before capturing or applying edits".into(),
        );
    }
    Ok(())
}

fn document_id(editor: &Editor, id: usize) -> Result<DocumentId, String> {
    editor
        .documents
        .keys()
        .copied()
        .find(|doc| document_id_to_usize(doc) == id)
        .ok_or_else(|| format!("Document {id} is no longer open"))
}

fn snapshot(doc: &Document, view: ViewId) -> Result<Snapshot<'_>, String> {
    if doc.text().len_bytes() > MAX_DOCUMENT_BYTES {
        return Err(format!("Document {} exceeds 8 MiB", doc.id()));
    }
    let path = doc
        .path()
        .map(|path| {
            path.to_str()
                .ok_or_else(|| "Document path is not UTF-8".to_owned())
        })
        .transpose()?;
    let range = doc
        .selections()
        .get(&view)
        .map(|selection| selection.primary())
        .unwrap_or_else(|| doc.origin());
    Ok(Snapshot {
        id: document_id_to_usize(&doc.id()),
        path,
        version: doc.version(),
        text: doc.text().to_string(),
        anchor: range.cursor(doc.text().slice(..)),
        selection: SnapshotSelection {
            start: range.from(),
            end: range.to(),
        },
        language: doc.language_name(),
    })
}

fn snapshot_view(editor: &Editor, doc: DocumentId) -> ViewId {
    let focus = editor.tree.focus;
    if editor
        .tree
        .try_get(focus)
        .is_some_and(|view| view.doc == doc)
    {
        return focus;
    }
    // Prefer a live view displaying the document, then a saved selection for an
    // inactive document. Do not replace an existing selection with the origin
    // merely because the focused view has never displayed this buffer.
    editor
        .tree
        .views()
        .find_map(|(view, _)| (view.doc == doc).then_some(view.id))
        .or_else(|| {
            let selections = editor.documents[&doc].selections();
            selections
                .contains_key(&focus)
                .then_some(focus)
                .or_else(|| {
                    selections
                        .keys()
                        .copied()
                        .find(|id| editor.tree.try_get(*id).is_some())
                })
        })
        .unwrap_or(focus)
}

fn document_snapshot_json(cx: &mut Context, id: SteelVal) -> String {
    encode((|| {
        check_completion(cx.editor)?;
        let id = usize::from_steelval(&id).map_err(|error| error.to_string())?;
        let id = document_id(cx.editor, id)?;
        snapshot(&cx.editor.documents[&id], snapshot_view(cx.editor, id))
    })())
}

fn snapshots_json(cx: &mut Context) -> String {
    encode((|| {
        check_completion(cx.editor)?;
        if cx.editor.documents.len() > MAX_DOCUMENTS {
            return Err("Snapshot batch exceeds 64 documents".into());
        }
        let total: usize = cx
            .editor
            .documents
            .values()
            .map(|doc| doc.text().len_bytes())
            .sum();
        if total > MAX_SNAPSHOT_BYTES {
            return Err("Snapshot batch exceeds 16 MiB".into());
        }
        let mut snapshots = cx
            .editor
            .documents
            .values()
            .map(|doc| snapshot(doc, snapshot_view(cx.editor, doc.id())))
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(view) = cx.editor.tree.try_get(cx.editor.tree.focus) {
            let focused = document_id_to_usize(&view.doc);
            if let Some(index) = snapshots.iter().position(|doc| doc.id == focused) {
                snapshots.swap(0, index);
            }
        }
        Ok(snapshots)
    })())
}

fn parse_request(json: &str) -> Result<ApplyRequest, String> {
    if json.len() > MAX_JSON_BYTES {
        return Err("Apply request exceeds 32 MiB".into());
    }
    let mut request: ApplyRequest =
        serde_json::from_str(json).map_err(|error| error.to_string())?;
    if request.documents.is_empty() || request.documents.len() > MAX_DOCUMENTS {
        return Err("Apply request must contain 1 to 64 documents".into());
    }
    let mut edits = 0;
    for doc in &mut request.documents {
        edits += doc.edits.len();
        if edits > MAX_EDITS {
            return Err("Apply request exceeds 8192 edits".into());
        }
        validate_edits(doc)?;
    }
    Ok(request)
}

fn validate_edits(doc: &mut ApplyDocument) -> Result<(), String> {
    if doc.text.len() > MAX_DOCUMENT_BYTES {
        return Err("Document preimage exceeds 8 MiB".into());
    }
    if doc.edits.is_empty() {
        return Err("Each document must contain at least one edit".into());
    }
    doc.edits
        .sort_unstable_by_key(|edit| (edit.start, edit.end));
    let chars = doc.text.chars().count();
    let mut previous: Option<&TextEdit> = None;
    let mut replacement_bytes = 0;
    for edit in &doc.edits {
        if edit.start > edit.end || edit.end > chars {
            return Err("Edit range is outside the document's Unicode scalar bounds".into());
        }
        if previous
            .is_some_and(|previous| edit.start < previous.end || edit.start == previous.start)
        {
            return Err("Edit ranges overlap or share an insertion point".into());
        }
        replacement_bytes += edit.text.len();
        if replacement_bytes > MAX_DOCUMENT_BYTES {
            return Err("Document replacement text exceeds 8 MiB".into());
        }
        previous = Some(edit);
    }
    Ok(())
}

fn expected_path(doc: &ApplyDocument) -> Result<Option<PathBuf>, String> {
    doc.path
        .as_deref()
        .map(|path| {
            let path = std::path::Path::new(path);
            if !path.is_absolute() {
                return Err("Document paths must be absolute".into());
            }
            Ok(helix_stdx::path::canonicalize(path))
        })
        .transpose()
}

fn validate_open(
    doc: &Document,
    expected: &ApplyDocument,
    path: Option<&std::path::Path>,
) -> Result<(), String> {
    if expected.version != Some(doc.version()) {
        return Err(format!(
            "Document {} has a stale or missing version",
            doc.id()
        ));
    }
    if doc.path() != path {
        return Err(format!("Document {} has a different path", doc.id()));
    }
    if doc.text() != expected.text.as_str() {
        return Err(format!(
            "Document {} no longer matches the expected text",
            doc.id()
        ));
    }
    if doc.version() == i32::MAX {
        return Err(format!("Document {} cannot advance its version", doc.id()));
    }
    Ok(())
}

// Decode with the same native encoding rules as Document::open, without adding
// the file to the editor before every target has passed preflight.
fn validate_closed(
    path: &std::path::Path,
    expected: &str,
    editor_config: bool,
) -> Result<helix_core::Rope, String> {
    let metadata = path
        .metadata()
        .map_err(|error| format!("{}: {error}", path.display()))?;
    if !metadata.is_file() || metadata.len() > MAX_DOCUMENT_BYTES as u64 {
        return Err(format!(
            "{} is not a regular file of at most 8 MiB",
            path.display()
        ));
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // A path may become a FIFO after the metadata check. Open without
        // blocking, then validate the descriptor before decoding any bytes.
        options.custom_flags(libc::O_NONBLOCK);
    }
    let file = options
        .open(path)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    let metadata = file.metadata().map_err(|error| error.to_string())?;
    if !metadata.is_file() || metadata.len() > MAX_DOCUMENT_BYTES as u64 {
        return Err(format!(
            "{} is not a regular file of at most 8 MiB",
            path.display()
        ));
    }
    let encoding = if editor_config {
        EditorConfig::find(path).encoding
    } else {
        None
    };
    let mut reader = file.take(MAX_DOCUMENT_BYTES as u64 + 1);
    let (text, _, _) = from_reader(&mut reader, encoding).map_err(|error| error.to_string())?;
    if reader.limit() == 0 || text.len_bytes() > MAX_DOCUMENT_BYTES {
        return Err(format!("{} exceeds 8 MiB", path.display()));
    }
    if text != expected {
        return Err(format!(
            "{} no longer matches the expected text",
            path.display()
        ));
    }
    Ok(text)
}

struct Target {
    id: Option<DocumentId>,
    path: Option<PathBuf>,
    transaction: Transaction,
}

fn preflight(editor: &Editor, request: &ApplyRequest) -> Result<Vec<Target>, String> {
    check_completion(editor)?;
    if editor.tree.try_get(editor.tree.focus).is_none() {
        return Err("No focused editor view is available".into());
    }
    let mut ids = HashSet::new();
    let mut paths = HashSet::new();
    let mut targets = Vec::with_capacity(request.documents.len());
    for expected in &request.documents {
        let path = expected_path(expected)?;
        if let Some(path) = &path {
            if !paths.insert(path.clone()) {
                return Err("Apply request contains duplicate document paths".into());
            }
        }
        let (id, transaction) = if let Some(id) = expected.id {
            let id = document_id(editor, id)?;
            if !ids.insert(id) {
                return Err("Apply request contains duplicate document ids".into());
            }
            let doc = &editor.documents[&id];
            validate_open(doc, expected, path.as_deref())?;
            (Some(id), prepare_transaction(doc.text(), expected)?)
        } else {
            let path = path.as_deref().ok_or("A closed document requires a path")?;
            if expected.version.is_some() {
                return Err("A version requires an open document id".into());
            }
            if editor.document_id_by_path(path).is_some() {
                return Err(format!(
                    "{} is open; capture its id and version before applying",
                    path.display()
                ));
            }
            let text = validate_closed(path, &expected.text, editor.config().editor_config)?;
            (None, prepare_transaction(&text, expected)?)
        };
        targets.push(Target {
            id,
            path,
            transaction,
        });
    }
    Ok(targets)
}

fn apply_request(editor: &mut Editor, request: ApplyRequest) -> Result<ApplyResponse, String> {
    let targets = preflight(editor, &request)?;
    let mut ids = Vec::with_capacity(targets.len());
    // Native loading preserves the focused document, view, and editor mode.
    // If loading fails, already loaded buffers remain open but unmodified.
    for target in &targets {
        let id = match (target.id, target.path.as_deref()) {
            (Some(id), _) => id,
            (None, Some(path)) => editor
                .open(path, Action::Load)
                .map_err(|error| error.to_string())?,
            (None, None) => return Err("A closed document requires a path".into()),
        };
        ids.push(id);
    }
    // Loading can run document-opened hooks and the disk may have changed.
    // Revalidate every preimage after all loads, before creating any changes.
    check_completion(editor)?;
    for ((id, target), expected) in ids.iter().zip(&targets).zip(&request.documents) {
        let doc = editor
            .documents
            .get(id)
            .ok_or("A target document was closed while loading")?;
        if target.id.is_some() {
            validate_open(doc, expected, target.path.as_deref())?;
        } else if doc.path() != target.path.as_deref()
            || doc.text() != expected.text.as_str()
            || doc.version() == i32::MAX
        {
            return Err(format!("Document {id} changed while loading"));
        }
    }
    let focus = editor.tree.focus;
    if editor.tree.try_get(focus).is_none() {
        return Err("The focused view was closed while loading".into());
    }
    let mut documents = Vec::with_capacity(ids.len());
    for (id, target) in ids.into_iter().zip(targets) {
        let view_id = editor.get_synced_view_id(id);
        let doc = editor
            .documents
            .get_mut(&id)
            .ok_or("A target document was closed")?;
        let view = editor.tree.get_mut(view_id);
        documents.push(apply_transaction(doc, view, &target.transaction)?);
    }
    Ok(ApplyResponse {
        ok: true,
        documents,
    })
}

fn prepare_transaction(
    text: &helix_core::Rope,
    expected: &ApplyDocument,
) -> Result<Transaction, String> {
    let removed: usize = expected
        .edits
        .iter()
        .map(|edit| text.slice(edit.start..edit.end).len_bytes())
        .sum();
    let inserted: usize = expected.edits.iter().map(|edit| edit.text.len()).sum();
    if text.len_bytes() - removed + inserted > MAX_DOCUMENT_BYTES {
        return Err("Resulting document exceeds 8 MiB".into());
    }
    Ok(Transaction::change(
        text,
        expected.edits.iter().map(|edit| {
            (
                edit.start,
                edit.end,
                (!edit.text.is_empty()).then(|| Tendril::from(edit.text.as_str())),
            )
        }),
    ))
}

fn apply_transaction(
    doc: &mut Document,
    view: &mut View,
    transaction: &Transaction,
) -> Result<AppliedDocument, String> {
    doc.ensure_view_init(view.id);
    view.sync_changes(doc);
    doc.append_changes_to_history(view);
    // Bounds and the full preimage were checked above. Native apply maps
    // every selection and view anchor and emits normal LSP notifications.
    if !doc.apply(transaction, view.id) {
        return Err(format!(
            "Document {} rejected the prepared transaction",
            doc.id()
        ));
    }
    doc.append_changes_to_history(view);
    Ok(AppliedDocument {
        id: document_id_to_usize(&doc.id()),
        version: doc.version(),
    })
}

fn apply_edits_json(cx: &mut Context, json: SteelVal) -> String {
    encode((|| {
        let json = SteelString::from_steelval(&json).map_err(|error| error.to_string())?;
        let request = parse_request(&json)?;
        apply_request(cx.editor, request)
    })())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use arc_swap::ArcSwap;
    use helix_core::{syntax, Rope, Selection};
    use helix_view::editor::Config;

    use super::*;

    fn document(text: &str) -> Document {
        Document::from(
            Rope::from(text),
            None,
            Arc::new(ArcSwap::from_pointee(Config::default())),
            Arc::new(ArcSwap::from_pointee(syntax::Loader::default())),
        )
    }

    fn proposal(doc: &Document, edits: serde_json::Value) -> ApplyDocument {
        parse_request(
            &serde_json::json!({
                "documents": [{
                    "id": document_id_to_usize(&doc.id()),
                    "version": doc.version(),
                    "path": doc.path(),
                    "text": doc.text().to_string(),
                    "edits": edits,
                }],
            })
            .to_string(),
        )
        .unwrap()
        .documents
        .remove(0)
    }

    #[test]
    fn unicode_edits_map_selection_and_have_an_isolated_undo_step() {
        let mut doc = document("a𐐀bc\n");
        let mut view = View::new(doc.id(), Default::default());
        doc.ensure_view_init(view.id);
        // Leave the user's previous edit uncommitted, as happens in insert mode.
        let user_edit = Transaction::change(doc.text(), [(4, 4, Some("!".into()))].into_iter());
        assert!(doc.apply(&user_edit, view.id));
        doc.set_selection(view.id, Selection::single(3, 4));
        let expected = proposal(
            &doc,
            serde_json::json!([
                {"start": 1, "end": 2, "text": "Ω中"}
            ]),
        );
        let before = snapshot(&doc, view.id).unwrap();
        assert_eq!(before.anchor, 3);
        assert_eq!((before.selection.start, before.selection.end), (3, 4));
        assert_eq!(before.text, "a𐐀bc!\n");
        validate_open(&doc, &expected, None).unwrap();
        let transaction = prepare_transaction(doc.text(), &expected).unwrap();
        apply_transaction(&mut doc, &mut view, &transaction).unwrap();
        assert_eq!(doc.text(), "aΩ中bc!\n");
        assert_eq!(doc.selection(view.id), &Selection::single(4, 5));
        assert!(doc.is_modified());
        assert!(doc.undo(&mut view));
        assert_eq!(doc.text(), "a𐐀bc!\n");
        assert_eq!(doc.selection(view.id), &Selection::single(3, 4));
        assert!(doc.undo(&mut view));
        assert_eq!(doc.text(), "a𐐀bc\n");
    }

    #[test]
    fn stale_version_text_and_path_are_independently_rejected() {
        let mut doc = document("same\n");
        let mut view = View::new(doc.id(), Default::default());
        doc.ensure_view_init(view.id);
        let expected = proposal(
            &doc,
            serde_json::json!([
                {"start": 0, "end": 1, "text": "S"}
            ]),
        );
        let transaction = prepare_transaction(doc.text(), &expected).unwrap();
        apply_transaction(&mut doc, &mut view, &transaction).unwrap();
        assert!(doc.undo(&mut view));
        assert_eq!(doc.text(), expected.text.as_str());
        // Returning to identical text does not make an old version valid again.
        assert!(validate_open(&doc, &expected, None).is_err());
        let mut fresh = proposal(
            &doc,
            serde_json::json!([
                {"start": 0, "end": 1, "text": "S"}
            ]),
        );
        fresh.text = "different\n".into();
        assert!(validate_open(&doc, &fresh, None).is_err());
        fresh.text = doc.text().to_string();
        assert!(validate_open(&doc, &fresh, Some(std::path::Path::new("/another-file"))).is_err());
    }

    #[test]
    fn malformed_scalar_ranges_and_ambiguous_insertions_are_rejected() {
        let doc = document("a𐐀\n");
        for edits in [
            serde_json::json!([{"start": 1, "end": 4, "text": ""}]),
            serde_json::json!([{"start": 2, "end": 1, "text": ""}]),
            serde_json::json!([
                {"start": 0, "end": 2, "text": "x"},
                {"start": 1, "end": 3, "text": "y"},
            ]),
            serde_json::json!([
                {"start": 1, "end": 1, "text": "x"},
                {"start": 1, "end": 1, "text": "y"},
            ]),
        ] {
            let json = serde_json::json!({"documents": [{
                "id": document_id_to_usize(&doc.id()), "version": doc.version(),
                "text": doc.text().to_string(), "edits": edits,
            }]})
            .to_string();
            assert!(parse_request(&json).is_err());
        }
        // An unsorted pair of adjacent, unambiguous edits is valid.
        let expected = proposal(
            &doc,
            serde_json::json!([
                {"start": 2, "end": 2, "text": "!"},
                {"start": 1, "end": 2, "text": "Ω"},
            ]),
        );
        let mut text = doc.text().clone();
        assert!(prepare_transaction(doc.text(), &expected)
            .unwrap()
            .apply(&mut text));
        assert_eq!(text, "aΩ!\n");
    }

    #[test]
    fn closed_file_preflight_checks_decoded_text_without_writing() {
        use std::io::Write;

        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"\xef\xbb\xbfhello\r\n").unwrap();
        validate_closed(file.path(), "hello\r\n", false).unwrap();
        assert!(validate_closed(file.path(), "hello\n", false).is_err());
        file.as_file_mut()
            .set_len((MAX_DOCUMENT_BYTES + 1) as u64)
            .unwrap();
        assert!(validate_closed(file.path(), "hello\r\n", false).is_err());
    }
}
