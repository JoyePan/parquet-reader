// Save and scalar conversion routines adapted from Fast Parquet Viewer (MIT).
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use arrow::array::*;
use arrow::compute::{cast_with_options, concat, CastOptions};
use arrow::datatypes::DataType;
use arrow::record_batch::RecordBatch;
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use parquet::arrow::ArrowWriter;
use parquet::file::properties::WriterProperties;
use rust_xlsxwriter::Workbook;
use serde::{Deserialize, Serialize};

const PAGE_SIZE: usize = 100;
const CHANGED: &str = "The file changed on disk. Refresh the tab before continuing.";
static SAVE_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
struct FileStamp {
    size: u64,
    modified: Option<SystemTime>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileSnapshot {
    path: PathBuf,
    stamp: FileStamp,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Column {
    name: String,
    dtype: String,
    nullable: bool,
    editable: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TableInfo {
    file: FileSnapshot,
    columns: Vec<Column>,
    row_count: usize,
    row_groups: usize,
    page_size: usize,
    page: Page,
}

#[derive(Serialize)]
pub struct Page {
    offset: usize,
    rows: Vec<Vec<Option<String>>>,
}

#[derive(Clone, Deserialize)]
pub struct CellEdit {
    row: usize,
    column: usize,
    value: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewColumn {
    name: String,
    dtype: String,
    nullable: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplaceResult {
    table: TableInfo,
    replaced: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchReplaceRequest {
    pub file: FileSnapshot,
    pub edits: Vec<CellEdit>,
    pub find: String,
    pub replace: String,
    pub column: Option<usize>,
    pub case_sensitive: bool,
    pub whole_cell: bool,
}

pub fn create_table(destination: &Path, columns: Vec<NewColumn>) -> Result<TableInfo, String> {
    if columns.is_empty() {
        return Err("Add at least one column.".into());
    }
    if !is_parquet(destination) {
        return Err("Use a .parquet or .parq extension.".into());
    }
    if columns.iter().any(|column| column.name.trim().is_empty()) {
        return Err("Every column needs a name.".into());
    }
    let mut names = std::collections::HashSet::new();
    if columns
        .iter()
        .any(|column| !names.insert(column.name.trim().to_lowercase()))
    {
        return Err("Column names must be unique.".into());
    }
    let fields = columns
        .into_iter()
        .map(|column| {
            let dtype = match column.dtype.as_str() {
                "string" => DataType::Utf8,
                "int32" => DataType::Int32,
                "int64" => DataType::Int64,
                "float64" => DataType::Float64,
                "bool" => DataType::Boolean,
                "date" => DataType::Date32,
                _ => return Err(format!("Unsupported column type: {}", column.dtype)),
            };
            Ok(arrow::datatypes::Field::new(
                column.name.trim(),
                dtype,
                column.nullable,
            ))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let schema = std::sync::Arc::new(arrow::datatypes::Schema::new(fields));
    let path = destination.to_path_buf();
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let temporary = tempfile::NamedTempFile::new_in(parent).map_err(|error| error.to_string())?;
    let writer = ArrowWriter::try_new(
        temporary.reopen().map_err(|error| error.to_string())?,
        schema,
        None,
    )
    .map_err(|error| error.to_string())?;
    writer
        .close()
        .map_err(|error| format!("Cannot finish Parquet file: {error}"))?;
    temporary
        .persist(&path)
        .map_err(|error| error.error.to_string())?;
    open_table(&path)
}

pub fn is_parquet(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("parquet") || ext.eq_ignore_ascii_case("parq"))
}

fn canonical_path(path: &Path) -> Result<PathBuf, String> {
    let canonical = path.canonicalize().map_err(|err| err.to_string())?;
    #[cfg(windows)]
    if let Some(path) = canonical.to_str() {
        if let Some(unc) = path.strip_prefix(r"\\?\UNC\") {
            return Ok(PathBuf::from(format!(r"\\{unc}")));
        }
        if let Some(drive) = path.strip_prefix(r"\\?\") {
            if drive.as_bytes().get(1) == Some(&b':') {
                return Ok(PathBuf::from(drive));
            }
        }
    }
    Ok(canonical)
}

fn open_builder(file: &FileSnapshot) -> Result<ParquetRecordBatchReaderBuilder<File>, String> {
    if file_stamp(&file.path)? != file.stamp {
        return Err(CHANGED.into());
    }
    ParquetRecordBatchReaderBuilder::try_new(File::open(&file.path).map_err(|err| err.to_string())?)
        .map_err(|err| format!("Cannot read Parquet: {err}"))
}

pub fn open_table(path: &Path) -> Result<TableInfo, String> {
    let path = canonical_path(path)?;
    if !is_parquet(&path) {
        return Err("Select a .parquet or .parq file.".into());
    }
    let file = FileSnapshot {
        stamp: file_stamp(&path)?,
        path,
    };
    let builder = open_builder(&file)?;
    let row_count = usize::try_from(builder.metadata().file_metadata().num_rows())
        .map_err(|_| "Row count exceeds the supported range")?;
    let row_groups = builder.metadata().num_row_groups();
    let columns = builder
        .schema()
        .fields()
        .iter()
        .map(|field| Column {
            name: field.name().clone(),
            dtype: friendly_dtype(field.data_type()),
            nullable: field.is_nullable(),
            editable: is_editable_type(field.data_type()),
        })
        .collect();
    let page = decode_page(&file, builder, 0)?;
    Ok(TableInfo {
        file,
        columns,
        row_count,
        row_groups,
        page_size: PAGE_SIZE,
        page,
    })
}

pub fn read_page(file: &FileSnapshot, offset: usize) -> Result<Page, String> {
    decode_page(file, open_builder(file)?, offset)
}

fn decode_page(
    file: &FileSnapshot,
    builder: ParquetRecordBatchReaderBuilder<File>,
    offset: usize,
) -> Result<Page, String> {
    let reader = builder
        .with_offset(offset)
        .with_limit(PAGE_SIZE)
        .build()
        .map_err(|err| err.to_string())?;
    let mut rows = Vec::new();
    for batch in reader {
        let batch = batch.map_err(|err| err.to_string())?;
        for row in 0..batch.num_rows() {
            rows.push(
                batch
                    .columns()
                    .iter()
                    .map(|column| {
                        (!column.is_null(row)).then(|| format_value(column.as_ref(), row))
                    })
                    .collect(),
            );
        }
    }
    if file_stamp(&file.path)? != file.stamp {
        return Err(CHANGED.into());
    }
    Ok(Page { offset, rows })
}

pub fn validate_edit(file: &FileSnapshot, edit: &CellEdit) -> Result<(), String> {
    let builder = open_builder(file)?;
    if edit.row as u64 >= builder.metadata().file_metadata().num_rows() as u64 {
        return Err("Row is outside this table.".into());
    }
    let field = builder
        .schema()
        .fields()
        .get(edit.column)
        .ok_or("Column is outside this table.")?;
    if !is_editable_type(field.data_type()) {
        return Err(format!("{} values are read-only.", field.data_type()));
    }
    if edit.value.is_none() && !field.is_nullable() {
        return Err("This column does not allow NULL.".into());
    }
    scalar_array(field.data_type(), edit.value.as_deref()).map(|_| ())
}

pub fn save_table(
    file: &FileSnapshot,
    edits: Vec<CellEdit>,
    destination: Option<&Path>,
) -> Result<FileSnapshot, String> {
    let _lock = SAVE_LOCK.lock().map_err(|err| err.to_string())?;
    let path = match destination {
        Some(path) if path.exists() => canonical_path(path)?,
        Some(path) => {
            let parent = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
                .unwrap_or_else(|| Path::new("."));
            canonical_path(parent)?.join(path.file_name().ok_or("Missing output filename.")?)
        }
        None => file.path.clone(),
    };
    if !is_parquet(&path) {
        return Err("Use a .parquet or .parq extension.".into());
    }
    if file_stamp(&file.path)? != file.stamp {
        return Err(CHANGED.into());
    }

    let stamp = if edits.is_empty() {
        if path != file.path {
            let parent = path.parent().ok_or("Missing output directory.")?;
            let mut temp =
                tempfile::NamedTempFile::new_in(parent).map_err(|err| err.to_string())?;
            let mut source = File::open(&file.path).map_err(|err| err.to_string())?;
            io::copy(&mut source, &mut temp).map_err(|err| err.to_string())?;
            temp.as_file().sync_all().map_err(|err| err.to_string())?;
            if file_stamp(&file.path)? != file.stamp {
                return Err(CHANGED.into());
            }
            drop(source);
            temp.persist(&path).map_err(|err| err.error.to_string())?;
        }
        file_stamp(&path)?
    } else {
        let edits = edits
            .into_iter()
            .map(|edit| ((edit.row, edit.column), edit.value))
            .collect();
        save_edited_file(&file.path, &path, file.stamp, &edits)?
    };
    Ok(FileSnapshot { path, stamp })
}

fn writer_properties_from(
    metadata: &parquet::file::metadata::ParquetMetaData,
) -> WriterProperties {
    let mut properties = WriterProperties::builder()
        .set_key_value_metadata(metadata.file_metadata().key_value_metadata().cloned());
    if let Some(row_group) = metadata.row_groups().first() {
        for column in row_group.columns() {
            properties = properties
                .set_column_compression(column.column_path().clone(), column.compression());
        }
    }
    properties.build()
}

fn edits_map(edits: Vec<CellEdit>) -> HashMap<(usize, usize), Option<String>> {
    edits
        .into_iter()
        .map(|edit| ((edit.row, edit.column), edit.value))
        .collect()
}

fn open_writer_and_temp(
    destination: &Path,
    schema: arrow::datatypes::SchemaRef,
    properties: WriterProperties,
) -> Result<(tempfile::NamedTempFile, ArrowWriter<File>), String> {
    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|e| format!("Cannot create temporary output file: {e}"))?;
    let output = temporary
        .reopen()
        .map_err(|e| format!("Cannot open temporary output file: {e}"))?;
    let writer = ArrowWriter::try_new(output, schema, Some(properties))
        .map_err(|e| format!("Cannot create output Parquet: {e}"))?;
    Ok((temporary, writer))
}

fn commit_temp(
    source: &Path,
    destination: &Path,
    expected_stamp: FileStamp,
    temporary: tempfile::NamedTempFile,
    writer: ArrowWriter<File>,
) -> Result<(), String> {
    writer
        .close()
        .map_err(|e| format!("Cannot finish output Parquet: {e}"))?;
    temporary
        .as_file()
        .sync_all()
        .map_err(|e| format!("Cannot flush output Parquet to disk: {e}"))?;
    if file_stamp(source)? != expected_stamp {
        return Err(
            "The source file changed while it was being updated. Reopen it before continuing"
                .to_string(),
        );
    }
    temporary
        .persist(destination)
        .map_err(|e| format!("Cannot publish updated Parquet file: {}", e.error))?;
    Ok(())
}

pub fn append_row(
    file: &FileSnapshot,
    edits: Vec<CellEdit>,
    values: Vec<Option<String>>,
) -> Result<TableInfo, String> {
    let _lock = SAVE_LOCK.lock().map_err(|err| err.to_string())?;
    let builder = open_builder(file)?;
    let schema = builder.schema().clone();
    if values.len() != schema.fields().len() {
        return Err("Row values do not match table column count.".into());
    }
    let new_columns: Vec<ArrayRef> = schema
        .fields()
        .iter()
        .zip(values.iter())
        .map(|(field, value)| {
            if value.is_none() && !field.is_nullable() {
                return Err(format!("Column {} does not allow NULL.", field.name()));
            }
            if !is_editable_type(field.data_type()) {
                if value.is_none() && field.is_nullable() {
                    return Ok(new_null_array(field.data_type(), 1));
                }
                return Err(format!(
                    "Column {} ({}) is read-only.",
                    field.name(),
                    field.data_type()
                ));
            }
            scalar_array(field.data_type(), value.as_deref())
                .map_err(|e| format!("Invalid value for column {}: {e}", field.name()))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let new_batch = RecordBatch::try_new(schema.clone(), new_columns)
        .map_err(|e| format!("Cannot build new row: {e}"))?;

    let properties = writer_properties_from(builder.metadata());
    let reader = builder
        .build()
        .map_err(|e| format!("Cannot build source reader: {e}"))?;
    let edit_map = edits_map(edits);
    let (temporary, mut writer) = open_writer_and_temp(&file.path, schema, properties)?;

    let mut first_row = 0;
    for batch in reader {
        let batch = batch.map_err(|e| format!("Cannot read source batch: {e}"))?;
        let next_row = first_row + batch.num_rows();
        let edited_batch = if edit_map.is_empty() {
            batch
        } else {
            apply_edits(&batch, first_row, &edit_map)?
        };
        writer
            .write(&edited_batch)
            .map_err(|e| format!("Cannot write output batch: {e}"))?;
        first_row = next_row;
    }
    if edit_map.keys().any(|(row, _)| *row >= first_row) {
        return Err("An edited row no longer exists in the source file".to_string());
    }
    writer
        .write(&new_batch)
        .map_err(|e| format!("Cannot write new row: {e}"))?;
    commit_temp(&file.path, &file.path, file.stamp, temporary, writer)?;
    open_table(&file.path)
}

pub fn delete_row(
    file: &FileSnapshot,
    edits: Vec<CellEdit>,
    target_row: usize,
) -> Result<TableInfo, String> {
    let _lock = SAVE_LOCK.lock().map_err(|err| err.to_string())?;
    let builder = open_builder(file)?;
    let total_rows = usize::try_from(builder.metadata().file_metadata().num_rows())
        .map_err(|_| "Row count exceeds the supported range")?;
    if target_row >= total_rows {
        return Err("Row is outside this table.".into());
    }
    let schema = builder.schema().clone();
    let properties = writer_properties_from(builder.metadata());
    let reader = builder
        .build()
        .map_err(|e| format!("Cannot build source reader: {e}"))?;
    let edit_map = edits_map(edits);
    let (temporary, mut writer) = open_writer_and_temp(&file.path, schema.clone(), properties)?;

    let mut first_row = 0;
    for batch in reader {
        let batch = batch.map_err(|e| format!("Cannot read source batch: {e}"))?;
        let count = batch.num_rows();
        let next_row = first_row + count;
        let edited_batch = if edit_map.is_empty() {
            batch
        } else {
            apply_edits(&batch, first_row, &edit_map)?
        };
        if target_row >= first_row && target_row < next_row {
            let local = target_row - first_row;
            if count > 1 {
                let mut columns = Vec::with_capacity(edited_batch.num_columns());
                for col in edited_batch.columns() {
                    let mut pieces: Vec<ArrayRef> = Vec::with_capacity(2);
                    if local > 0 {
                        pieces.push(col.slice(0, local));
                    }
                    if local + 1 < count {
                        pieces.push(col.slice(local + 1, count - local - 1));
                    }
                    let refs: Vec<&dyn Array> = pieces.iter().map(|a| a.as_ref()).collect();
                    columns.push(
                        concat(&refs).map_err(|e| format!("Cannot remove row: {e}"))?,
                    );
                }
                let trimmed = RecordBatch::try_new(schema.clone(), columns)
                    .map_err(|e| format!("Cannot assemble trimmed batch: {e}"))?;
                writer
                    .write(&trimmed)
                    .map_err(|e| format!("Cannot write output batch: {e}"))?;
            }
        } else {
            writer
                .write(&edited_batch)
                .map_err(|e| format!("Cannot write output batch: {e}"))?;
        }
        first_row = next_row;
    }
    commit_temp(&file.path, &file.path, file.stamp, temporary, writer)?;
    open_table(&file.path)
}

fn replace_text(
    input: &str,
    find: &str,
    replacement: &str,
    case_sensitive: bool,
    whole_cell: bool,
) -> Option<String> {
    if whole_cell {
        let matched = if case_sensitive {
            input == find
        } else {
            input.to_lowercase() == find.to_lowercase()
        };
        return matched.then(|| replacement.to_string());
    }
    if case_sensitive {
        if !input.contains(find) {
            return None;
        }
        return Some(input.replace(find, replacement));
    }
    // Case-insensitive substring replacement preserving original unmatched slices.
    let needle_lower = find.to_lowercase();
    if needle_lower.is_empty() {
        return None;
    }
    let mut out = String::with_capacity(input.len());
    let mut pos = 0;
    let mut matched_any = false;
    while pos < input.len() {
        let rest = &input[pos..];
        let rest_lower = rest.to_lowercase();
        if let Some(byte_idx) = rest_lower.find(&needle_lower) {
            // Map byte_idx in lowercased string safely by counting chars
            let prefix_chars = rest_lower[..byte_idx].chars().count();
            let match_chars = needle_lower.chars().count();
            let orig_start = rest
                .char_indices()
                .nth(prefix_chars)
                .map(|(i, _)| i)
                .unwrap_or(rest.len());
            let orig_end = rest[orig_start..]
                .char_indices()
                .nth(match_chars)
                .map(|(i, _)| orig_start + i)
                .unwrap_or(rest.len());
            out.push_str(&rest[..orig_start]);
            out.push_str(replacement);
            pos += orig_end;
            matched_any = true;
        } else {
            out.push_str(rest);
            break;
        }
    }
    matched_any.then_some(out)
}

pub fn batch_replace(req: BatchReplaceRequest) -> Result<ReplaceResult, String> {
    let _lock = SAVE_LOCK.lock().map_err(|err| err.to_string())?;
    if req.find.is_empty() {
        return Err("Enter text to find.".into());
    }
    let builder = open_builder(&req.file)?;
    let schema = builder.schema().clone();
    let target_cols: Vec<usize> = match req.column {
        Some(idx) => {
            let field = schema
                .fields()
                .get(idx)
                .ok_or("Column is outside this table.")?;
            if !is_editable_type(field.data_type()) {
                return Err(format!(
                    "Column {} ({}) is read-only.",
                    field.name(),
                    field.data_type()
                ));
            }
            vec![idx]
        }
        None => schema
            .fields()
            .iter()
            .enumerate()
            .filter_map(|(i, f)| {
                matches!(f.data_type(), DataType::Utf8 | DataType::LargeUtf8).then_some(i)
            })
            .collect(),
    };
    if target_cols.is_empty() {
        return Err("No editable text columns found.".into());
    }

    let properties = writer_properties_from(builder.metadata());
    let reader = builder
        .build()
        .map_err(|e| format!("Cannot build source reader: {e}"))?;
    let edit_map = edits_map(req.edits);
    let (temporary, mut writer) = open_writer_and_temp(&req.file.path, schema.clone(), properties)?;

    let mut first_row = 0;
    let mut replaced = 0usize;
    for batch in reader {
        let batch = batch.map_err(|e| format!("Cannot read source batch: {e}"))?;
        let count = batch.num_rows();
        let next_row = first_row + count;
        let base_batch = if edit_map.is_empty() {
            batch
        } else {
            apply_edits(&batch, first_row, &edit_map)?
        };
        let mut batch_edits: HashMap<(usize, usize), Option<String>> = HashMap::new();
        for &col_idx in &target_cols {
            let col = base_batch.column(col_idx);
            for local_row in 0..count {
                if col.is_null(local_row) {
                    continue;
                }
                let current = format_value(col.as_ref(), local_row);
                if let Some(next_val) = replace_text(
                    &current,
                    &req.find,
                    &req.replace,
                    req.case_sensitive,
                    req.whole_cell,
                ) {
                    if next_val != current {
                        batch_edits.insert((first_row + local_row, col_idx), Some(next_val));
                        replaced += 1;
                    }
                }
            }
        }
        let final_batch = if batch_edits.is_empty() {
            base_batch
        } else {
            apply_edits(&base_batch, first_row, &batch_edits)?
        };
        writer
            .write(&final_batch)
            .map_err(|e| format!("Cannot write output batch: {e}"))?;
        first_row = next_row;
    }

    if replaced == 0 {
        drop(writer);
        drop(temporary);
        return Ok(ReplaceResult {
            table: open_table(&req.file.path)?,
            replaced: 0,
        });
    }
    commit_temp(&req.file.path, &req.file.path, req.file.stamp, temporary, writer)?;
    Ok(ReplaceResult {
        table: open_table(&req.file.path)?,
        replaced,
    })
}

pub fn export_table(
    file: &FileSnapshot,
    edits: Vec<CellEdit>,
    destination: &Path,
    format: &str,
) -> Result<(), String> {
    let expected_extension = match format {
        "csv" => "csv",
        "xlsx" => "xlsx",
        _ => return Err("Choose CSV or XLSX as the export format.".into()),
    };
    if !destination
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case(expected_extension))
    {
        return Err(format!(
            "The export file must use the .{expected_extension} extension."
        ));
    }

    let path = if destination.exists() {
        canonical_path(destination)?
    } else {
        let parent = destination
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        canonical_path(parent)?.join(destination.file_name().ok_or("Missing export filename.")?)
    };
    if path == file.path {
        return Err("Choose a different file from the source Parquet table.".into());
    }

    let builder = open_builder(file)?;
    let row_count = builder.metadata().file_metadata().num_rows() as usize;
    let column_count = builder.schema().fields().len();
    if edits
        .iter()
        .any(|edit| edit.row >= row_count || edit.column >= column_count)
    {
        return Err("An edited cell is outside the current table.".into());
    }
    let edits = edits
        .into_iter()
        .map(|edit| ((edit.row, edit.column), edit.value))
        .collect::<HashMap<_, _>>();
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|error| format!("Cannot create temporary export file: {error}"))?;

    match format {
        "csv" => export_csv(file, builder, &edits, temporary, &path),
        "xlsx" => export_xlsx(file, builder, &edits, temporary, &path),
        _ => unreachable!(),
    }
}

fn export_csv(
    file: &FileSnapshot,
    builder: ParquetRecordBatchReaderBuilder<File>,
    edits: &HashMap<(usize, usize), Option<String>>,
    mut temporary: tempfile::NamedTempFile,
    destination: &Path,
) -> Result<(), String> {
    let headers = builder.schema().fields();
    let row_count = builder.metadata().file_metadata().num_rows() as usize;
    {
        let mut writer = BufWriter::new(temporary.as_file_mut());
        writer
            .write_all(b"\xEF\xBB\xBF")
            .map_err(|error| error.to_string())?;
        write_csv_record(
            &mut writer,
            headers.iter().map(|field| field.name().as_str()),
        )
        .map_err(|error| format!("Cannot write CSV headers: {error}"))?;

        let mut first_row = 0;
        let reader = builder.build().map_err(|error| error.to_string())?;
        for batch in reader {
            let batch = batch.map_err(|error| format!("Cannot read source batch: {error}"))?;
            let batch = apply_edits(&batch, first_row, edits)?;
            for row in 0..batch.num_rows() {
                let values = batch.columns().iter().map(|column| {
                    if column.is_null(row) {
                        String::new()
                    } else {
                        format_value(column.as_ref(), row)
                    }
                });
                write_csv_record(&mut writer, values)
                    .map_err(|error| format!("Cannot write CSV row: {error}"))?;
            }
            first_row += batch.num_rows();
        }
        if first_row != row_count {
            return Err("The source row count changed during export.".into());
        }
        writer.flush().map_err(|error| error.to_string())?;
    }
    publish_export(file, temporary, destination)
}

fn write_csv_record<W: Write>(
    writer: &mut W,
    fields: impl IntoIterator<Item = impl AsRef<str>>,
) -> io::Result<()> {
    let mut first = true;
    for field in fields {
        if !first {
            writer.write_all(b",")?;
        }
        first = false;
        let field = field.as_ref();
        if field.contains([',', '"', '\r', '\n']) {
            writer.write_all(b"\"")?;
            writer.write_all(field.replace('"', "\"\"").as_bytes())?;
            writer.write_all(b"\"")?;
        } else {
            writer.write_all(field.as_bytes())?;
        }
    }
    writer.write_all(b"\r\n")
}

fn export_xlsx(
    file: &FileSnapshot,
    builder: ParquetRecordBatchReaderBuilder<File>,
    edits: &HashMap<(usize, usize), Option<String>>,
    temporary: tempfile::NamedTempFile,
    destination: &Path,
) -> Result<(), String> {
    const MAX_ROWS: usize = 1_048_576;
    const MAX_COLUMNS: usize = 16_384;
    let row_count = builder.metadata().file_metadata().num_rows() as usize;
    let column_count = builder.schema().fields().len();
    if row_count + 1 > MAX_ROWS {
        return Err("XLSX supports up to 1,048,575 data rows plus a header row.".into());
    }
    if column_count > MAX_COLUMNS {
        return Err("XLSX supports up to 16,384 columns.".into());
    }

    let temporary_path = temporary.into_temp_path();
    let mut workbook = Workbook::new();
    let worksheet = workbook
        .add_worksheet_with_constant_memory()
        .map_err(|error| format!("Cannot create XLSX worksheet: {error}"))?;
    for (column, field) in builder.schema().fields().iter().enumerate() {
        worksheet
            .write_string(0, column as u16, field.name())
            .map_err(|error| format!("Cannot write XLSX header: {error}"))?;
    }

    let reader = builder.build().map_err(|error| error.to_string())?;
    let mut first_row = 0;
    for batch in reader {
        let batch = batch.map_err(|error| format!("Cannot read source batch: {error}"))?;
        let batch = apply_edits(&batch, first_row, edits)?;
        for row in 0..batch.num_rows() {
            for (column, values) in batch.columns().iter().enumerate() {
                write_xlsx_cell(
                    worksheet,
                    (first_row + row + 1) as u32,
                    column as u16,
                    values.as_ref(),
                    row,
                )
                .map_err(|error| format!("Cannot write XLSX cell: {error}"))?;
            }
        }
        first_row += batch.num_rows();
    }
    if first_row != row_count {
        return Err("The source row count changed during export.".into());
    }
    if file_stamp(&file.path)? != file.stamp {
        return Err(CHANGED.into());
    }
    workbook
        .save(&temporary_path)
        .map_err(|error| format!("Cannot finish XLSX export: {error}"))?;
    fs::OpenOptions::new()
        .write(true)
        .open(&temporary_path)
        .and_then(|file| file.sync_all())
        .map_err(|error| format!("Cannot flush XLSX export: {error}"))?;
    temporary_path
        .persist(destination)
        .map_err(|error| format!("Cannot publish XLSX export: {}", error.error))?;
    Ok(())
}

fn write_xlsx_cell(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    column: u16,
    values: &dyn Array,
    index: usize,
) -> Result<(), rust_xlsxwriter::XlsxError> {
    if values.is_null(index) {
        return worksheet
            .write_blank(row, column, &rust_xlsxwriter::Format::new())
            .map(|_| ());
    }
    let value = format_value(values, index);
    match values.data_type() {
        DataType::Boolean => worksheet
            .write_boolean(row, column, value == "true")
            .map(|_| ()),
        DataType::Int8
        | DataType::Int16
        | DataType::Int32
        | DataType::UInt8
        | DataType::UInt16
        | DataType::UInt32
        | DataType::Float32
        | DataType::Float64 => {
            if let Ok(number) = value.parse::<f64>() {
                if number.is_finite() {
                    return worksheet.write_number(row, column, number).map(|_| ());
                }
            }
            worksheet.write_string(row, column, value).map(|_| ())
        }
        DataType::Int64 | DataType::UInt64 => {
            let digits = value.trim_start_matches(['-', '+', '0']).len();
            if digits <= 15 {
                if let Ok(number) = value.parse::<f64>() {
                    return worksheet.write_number(row, column, number).map(|_| ());
                }
            }
            worksheet.write_string(row, column, value).map(|_| ())
        }
        _ => worksheet.write_string(row, column, value).map(|_| ()),
    }
}

fn publish_export(
    source: &FileSnapshot,
    temporary: tempfile::NamedTempFile,
    destination: &Path,
) -> Result<(), String> {
    if file_stamp(&source.path)? != source.stamp {
        return Err(CHANGED.into());
    }
    temporary
        .as_file()
        .sync_all()
        .map_err(|error| format!("Cannot flush export file: {error}"))?;
    temporary
        .persist(destination)
        .map_err(|error| format!("Cannot publish export file: {}", error.error))?;
    Ok(())
}

fn save_edited_file(
    source: &Path,
    destination: &Path,
    expected_stamp: FileStamp,
    edits: &HashMap<(usize, usize), Option<String>>,
) -> Result<FileStamp, String> {
    if edits.is_empty() {
        return Err("There are no changes to save".to_string());
    }

    let source_stamp = file_stamp(source)?;
    if source_stamp != expected_stamp {
        return Err(
            "The source file changed after it was opened. Reopen it before saving".to_string(),
        );
    }

    let source_file = File::open(source).map_err(|e| format!("Cannot open source file: {e}"))?;
    let builder = ParquetRecordBatchReaderBuilder::try_new(source_file)
        .map_err(|e| format!("Cannot read source Parquet: {e}"))?;
    let schema = builder.schema().clone();
    if edits
        .keys()
        .any(|(_, column)| *column >= schema.fields().len())
    {
        return Err("An edited column no longer exists in the source file".to_string());
    }
    let metadata = builder.metadata();
    let mut properties = WriterProperties::builder()
        .set_key_value_metadata(metadata.file_metadata().key_value_metadata().cloned());
    if let Some(row_group) = metadata.row_groups().first() {
        for column in row_group.columns() {
            properties = properties
                .set_column_compression(column.column_path().clone(), column.compression());
        }
    }
    let reader = builder
        .build()
        .map_err(|e| format!("Cannot build source reader: {e}"))?;

    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|e| format!("Cannot create temporary output file: {e}"))?;
    let output = temporary
        .reopen()
        .map_err(|e| format!("Cannot open temporary output file: {e}"))?;
    let mut writer = ArrowWriter::try_new(output, schema, Some(properties.build()))
        .map_err(|e| format!("Cannot create output Parquet: {e}"))?;

    let mut first_row = 0;
    for batch in reader {
        let batch = batch.map_err(|e| format!("Cannot read source batch: {e}"))?;
        let next_row = first_row + batch.num_rows();
        let edited_batch = apply_edits(&batch, first_row, edits)?;
        writer
            .write(&edited_batch)
            .map_err(|e| format!("Cannot write output batch: {e}"))?;
        first_row = next_row;
    }

    if edits.keys().any(|(row, _)| *row >= first_row) {
        return Err("An edited row no longer exists in the source file".to_string());
    }

    writer
        .close()
        .map_err(|e| format!("Cannot finish output Parquet: {e}"))?;
    temporary
        .as_file()
        .sync_all()
        .map_err(|e| format!("Cannot flush output Parquet to disk: {e}"))?;

    if file_stamp(source)? != expected_stamp {
        return Err(
            "The source file changed while it was being saved. Reopen it before saving".to_string(),
        );
    }

    temporary
        .persist(destination)
        .map_err(|e| format!("Cannot publish edited Parquet file: {}", e.error))?;
    file_stamp(destination)
}

fn file_stamp(path: &Path) -> Result<FileStamp, String> {
    let metadata = fs::metadata(path).map_err(|e| format!("Cannot inspect file: {e}"))?;
    Ok(FileStamp {
        size: metadata.len(),
        modified: metadata.modified().ok(),
    })
}

fn apply_edits(
    batch: &RecordBatch,
    first_row: usize,
    edits: &HashMap<(usize, usize), Option<String>>,
) -> Result<RecordBatch, String> {
    let schema = batch.schema();
    let mut columns = batch.columns().to_vec();
    let end_row = first_row + batch.num_rows();

    for column in 0..batch.num_columns() {
        let mut changes: Vec<(usize, &Option<String>)> = edits
            .iter()
            .filter_map(|((row, edit_column), value)| {
                (*edit_column == column && *row >= first_row && *row < end_row)
                    .then_some((*row, value))
            })
            .collect();
        changes.sort_unstable_by_key(|(row, _)| *row);
        if changes.is_empty() {
            continue;
        }

        let field = schema.field(column);
        let original = batch.column(column);
        let mut pieces: Vec<ArrayRef> = Vec::with_capacity(changes.len() * 2 + 1);
        let mut cursor = 0;

        for (global_row, value) in changes {
            let local_row = global_row - first_row;
            if local_row > cursor {
                pieces.push(original.slice(cursor, local_row - cursor));
            }
            if value.is_none() && !field.is_nullable() {
                return Err(format!(
                    "Column {} does not allow null values",
                    field.name()
                ));
            }
            pieces.push(
                scalar_array(field.data_type(), value.as_deref())
                    .map_err(|e| format!("Invalid value for column {}: {e}", field.name()))?,
            );
            cursor = local_row + 1;
        }

        if cursor < batch.num_rows() {
            pieces.push(original.slice(cursor, batch.num_rows() - cursor));
        }

        let piece_refs: Vec<&dyn Array> = pieces.iter().map(|array| array.as_ref()).collect();
        columns[column] = concat(&piece_refs)
            .map_err(|e| format!("Cannot rebuild column {}: {e}", field.name()))?;
    }

    RecordBatch::try_new(schema, columns).map_err(|e| format!("Cannot assemble edited batch: {e}"))
}

fn is_editable_type(data_type: &DataType) -> bool {
    match data_type {
        DataType::Boolean
        | DataType::Int8
        | DataType::Int16
        | DataType::Int32
        | DataType::Int64
        | DataType::UInt8
        | DataType::UInt16
        | DataType::UInt32
        | DataType::UInt64
        | DataType::Float16
        | DataType::Float32
        | DataType::Float64
        | DataType::Utf8
        | DataType::LargeUtf8
        | DataType::Date32
        | DataType::Date64
        | DataType::Decimal128(_, _)
        | DataType::Decimal256(_, _) => true,
        DataType::Timestamp(_, timezone) => timezone.is_none(),
        _ => false,
    }
}

fn scalar_array(data_type: &DataType, value: Option<&str>) -> Result<ArrayRef, String> {
    let Some(value) = value else {
        return Ok(new_null_array(data_type, 1));
    };

    if !is_editable_type(data_type) {
        return Err(format!("{} values cannot be edited", data_type));
    }

    if let DataType::Decimal128(_, scale) | DataType::Decimal256(_, scale) = data_type {
        let unsigned = value.trim_start_matches(['+', '-']);
        let (integer, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
        if !unsigned
            .chars()
            .all(|character| character.is_ascii_digit() || character == '.')
        {
            return Err("Enter the decimal using digits and a decimal point".to_string());
        }
        if fraction.trim_end_matches('0').len() > (*scale).max(0) as usize {
            return Err(format!(
                "This decimal allows at most {} fractional digits",
                (*scale).max(0)
            ));
        }
        if *scale < 0
            && integer
                .chars()
                .rev()
                .take(-(*scale as i16) as usize)
                .any(|digit| digit != '0')
        {
            return Err(format!(
                "This decimal requires a multiple of 10^{}",
                -(*scale as i16)
            ));
        }
    }

    if let DataType::Timestamp(unit, _) = data_type {
        let precision = match unit {
            arrow::datatypes::TimeUnit::Second => 0,
            arrow::datatypes::TimeUnit::Millisecond => 3,
            arrow::datatypes::TimeUnit::Microsecond => 6,
            arrow::datatypes::TimeUnit::Nanosecond => 9,
        };
        let fraction = value
            .split_once('.')
            .map(|(_, tail)| {
                tail.chars()
                    .take_while(char::is_ascii_digit)
                    .collect::<String>()
            })
            .unwrap_or_default();
        if fraction.trim_end_matches('0').len() > precision {
            return Err(format!(
                "This timestamp allows at most {precision} fractional digits"
            ));
        }
    }

    let text = StringArray::from(vec![value]);
    let options = CastOptions {
        safe: false,
        ..Default::default()
    };
    let array = cast_with_options(&text, data_type, &options).map_err(|e| e.to_string())?;
    if array.is_null(0) {
        return Err("value could not be converted to this data type".to_string());
    }
    Ok(array)
}

fn friendly_dtype(dt: &DataType) -> String {
    match dt {
        DataType::Boolean => "bool".into(),
        DataType::Int8 => "int8".into(),
        DataType::Int16 => "int16".into(),
        DataType::Int32 => "int32".into(),
        DataType::Int64 => "int64".into(),
        DataType::UInt8 => "uint8".into(),
        DataType::UInt16 => "uint16".into(),
        DataType::UInt32 => "uint32".into(),
        DataType::UInt64 => "uint64".into(),
        DataType::Float16 => "float16".into(),
        DataType::Float32 => "float32".into(),
        DataType::Float64 => "float64".into(),
        DataType::Utf8 | DataType::LargeUtf8 => "string".into(),
        DataType::Binary | DataType::LargeBinary => "bytes".into(),
        DataType::Date32 | DataType::Date64 => "date".into(),
        DataType::Timestamp(u, tz) => {
            let tz_str = tz.as_deref().unwrap_or("no tz");
            format!("timestamp[{u:?}, {tz_str}]")
        }
        DataType::List(f) => format!("list<{}>", friendly_dtype(f.data_type())),
        DataType::Struct(_) => "struct".into(),
        DataType::Dictionary(_, v) => format!("dict<{}>", friendly_dtype(v)),
        DataType::Decimal128(p, s) => format!("decimal({p},{s})"),
        other => format!("{other:?}"),
    }
}

fn format_value(array: &dyn Array, idx: usize) -> String {
    if array.is_null(idx) {
        return String::new();
    }
    use arrow::array::*;
    use arrow::datatypes::DataType::*;
    match array.data_type() {
        Boolean => {
            let a = array.as_any().downcast_ref::<BooleanArray>().unwrap();
            a.value(idx).to_string()
        }
        Int8 => array
            .as_any()
            .downcast_ref::<Int8Array>()
            .unwrap()
            .value(idx)
            .to_string(),
        Int16 => array
            .as_any()
            .downcast_ref::<Int16Array>()
            .unwrap()
            .value(idx)
            .to_string(),
        Int32 => array
            .as_any()
            .downcast_ref::<Int32Array>()
            .unwrap()
            .value(idx)
            .to_string(),
        Int64 => array
            .as_any()
            .downcast_ref::<Int64Array>()
            .unwrap()
            .value(idx)
            .to_string(),
        UInt8 => array
            .as_any()
            .downcast_ref::<UInt8Array>()
            .unwrap()
            .value(idx)
            .to_string(),
        UInt16 => array
            .as_any()
            .downcast_ref::<UInt16Array>()
            .unwrap()
            .value(idx)
            .to_string(),
        UInt32 => array
            .as_any()
            .downcast_ref::<UInt32Array>()
            .unwrap()
            .value(idx)
            .to_string(),
        UInt64 => array
            .as_any()
            .downcast_ref::<UInt64Array>()
            .unwrap()
            .value(idx)
            .to_string(),
        Float32 => array
            .as_any()
            .downcast_ref::<Float32Array>()
            .unwrap()
            .value(idx)
            .to_string(),
        Float64 => array
            .as_any()
            .downcast_ref::<Float64Array>()
            .unwrap()
            .value(idx)
            .to_string(),
        Utf8 => array
            .as_any()
            .downcast_ref::<StringArray>()
            .unwrap()
            .value(idx)
            .to_string(),
        LargeUtf8 => array
            .as_any()
            .downcast_ref::<LargeStringArray>()
            .unwrap()
            .value(idx)
            .to_string(),
        Date32 => {
            let days = array
                .as_any()
                .downcast_ref::<Date32Array>()
                .unwrap()
                .value(idx);
            format_date32(days)
        }
        Date64 => {
            let ms = array
                .as_any()
                .downcast_ref::<Date64Array>()
                .unwrap()
                .value(idx);
            format_date64(ms)
        }
        Timestamp(arrow::datatypes::TimeUnit::Millisecond, _) => {
            let v = array
                .as_any()
                .downcast_ref::<TimestampMillisecondArray>()
                .unwrap()
                .value(idx);
            format_timestamp_ms(v)
        }
        Timestamp(arrow::datatypes::TimeUnit::Microsecond, _) => {
            let v = array
                .as_any()
                .downcast_ref::<TimestampMicrosecondArray>()
                .unwrap()
                .value(idx);
            format_timestamp_us(v)
        }
        Timestamp(arrow::datatypes::TimeUnit::Nanosecond, _) => {
            let v = array
                .as_any()
                .downcast_ref::<TimestampNanosecondArray>()
                .unwrap()
                .value(idx);
            format_timestamp_ns(v)
        }
        Timestamp(arrow::datatypes::TimeUnit::Second, _) => {
            let v = array
                .as_any()
                .downcast_ref::<TimestampSecondArray>()
                .unwrap()
                .value(idx);
            format_timestamp_s(v)
        }
        _ => {
            // Fallback: use arrow's built-in display
            use arrow::util::display::ArrayFormatter;
            use arrow::util::display::FormatOptions;
            let opts = FormatOptions::default();
            ArrayFormatter::try_new(array, &opts)
                .map(|f| f.value(idx).to_string())
                .unwrap_or_else(|_| "<?>".to_string())
        }
    }
}

// ── Date/time helpers ────────────────────────────────────────────────────────

fn format_date32(days: i32) -> String {
    // days since 1970-01-01
    let epoch = 2440588i64; // Julian day of 1970-01-01
    let jd = days as i64 + epoch;
    let (y, m, d) = julian_to_ymd(jd);
    format!("{y:04}-{m:02}-{d:02}")
}

fn format_date64(ms: i64) -> String {
    format_date32(ms.div_euclid(86_400_000) as i32)
}

#[cfg(test)]
mod export_tests {
    use super::*;

    #[test]
    fn exports_all_rows_and_pending_edits_to_csv_and_xlsx() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("source.parquet");
        let csv = directory.path().join("table.csv");
        let xlsx = directory.path().join("table.xlsx");
        let schema = std::sync::Arc::new(arrow::datatypes::Schema::new(vec![
            arrow::datatypes::Field::new("description", DataType::Utf8, true),
            arrow::datatypes::Field::new("count", DataType::Int64, false),
        ]));
        let batch = RecordBatch::try_new(
            schema.clone(),
            vec![
                std::sync::Arc::new(StringArray::from(vec![
                    Some("comma, and \"quote\""),
                    Some("two\nlines"),
                ])),
                std::sync::Arc::new(Int64Array::from(vec![10, 9007199254740993])),
            ],
        )
        .unwrap();
        let mut writer =
            ArrowWriter::try_new(File::create(&source).unwrap(), schema, None).unwrap();
        writer.write(&batch).unwrap();
        writer.close().unwrap();
        let info = open_table(&source).unwrap();
        fs::write(&csv, "previous export").unwrap();
        fs::write(&xlsx, "previous export").unwrap();
        let edits = vec![CellEdit {
            row: 0,
            column: 1,
            value: Some("42".into()),
        }];

        export_table(&info.file, edits.clone(), &csv, "csv").unwrap();
        export_table(&info.file, edits, &xlsx, "xlsx").unwrap();

        let csv_bytes = fs::read(csv).unwrap();
        assert!(csv_bytes.starts_with(b"\xEF\xBB\xBF"));
        let csv_text = String::from_utf8(csv_bytes[3..].to_vec()).unwrap();
        assert!(csv_text.contains("description,count\r\n"));
        assert!(csv_text.contains("\"comma, and \"\"quote\"\"\",42\r\n"));
        assert!(csv_text.contains("\"two\nlines\",9007199254740993\r\n"));

        let xlsx_bytes = fs::read(xlsx).unwrap();
        assert!(xlsx_bytes.starts_with(b"PK\x03\x04"));
        assert!(xlsx_bytes.len() > 500);
    }

    #[test]
    fn export_rejects_unsupported_formats_without_changing_the_source() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("source.parquet");
        let output = directory.path().join("unused.xlsx");
        let schema = std::sync::Arc::new(arrow::datatypes::Schema::new(vec![
            arrow::datatypes::Field::new("value", DataType::Int32, false),
        ]));
        let writer = ArrowWriter::try_new(File::create(&source).unwrap(), schema, None).unwrap();
        writer.close().unwrap();
        let info = open_table(&source).unwrap();

        let error = export_table(&info.file, Vec::new(), &output, "parquet").unwrap_err();
        assert!(error.contains("CSV or XLSX"));
        assert!(open_table(&source).is_ok());
    }
}

fn format_timestamp_s(s: i64) -> String {
    let days = s.div_euclid(86_400) as i32;
    let time = s.rem_euclid(86_400);
    let date = format_date32(days);
    let h = time / 3600;
    let m = (time % 3600) / 60;
    let sec = time % 60;
    format!("{date} {h:02}:{m:02}:{sec:02}")
}

fn format_timestamp_ms(ms: i64) -> String {
    let days = ms.div_euclid(86_400_000) as i32;
    let rem = ms.rem_euclid(86_400_000);
    let date = format_date32(days);
    let h = rem / 3_600_000;
    let m = (rem % 3_600_000) / 60_000;
    let s = (rem % 60_000) / 1_000;
    let millis = rem % 1_000;
    format!("{date} {h:02}:{m:02}:{s:02}.{millis:03}")
}

fn format_timestamp_us(us: i64) -> String {
    let days = us.div_euclid(86_400_000_000) as i32;
    let rem = us.rem_euclid(86_400_000_000);
    let date = format_date32(days);
    let h = rem / 3_600_000_000;
    let m = (rem % 3_600_000_000) / 60_000_000;
    let s = (rem % 60_000_000) / 1_000_000;
    let us_part = rem % 1_000_000;
    format!("{date} {h:02}:{m:02}:{s:02}.{us_part:06}")
}

fn format_timestamp_ns(ns: i64) -> String {
    let days = ns.div_euclid(86_400_000_000_000) as i32;
    let rem = ns.rem_euclid(86_400_000_000_000);
    let date = format_date32(days);
    let h = rem / 3_600_000_000_000;
    let m = (rem % 3_600_000_000_000) / 60_000_000_000;
    let s = (rem % 60_000_000_000) / 1_000_000_000;
    let ns_part = rem % 1_000_000_000;
    format!("{date} {h:02}:{m:02}:{s:02}.{ns_part:09}")
}

fn julian_to_ymd(jd: i64) -> (i32, u32, u32) {
    // Algorithm from https://en.wikipedia.org/wiki/Julian_day#Julian_day_number_calculation
    let l = jd + 68569;
    let n = 4 * l / 146097;
    let l = l - (146097 * n + 3) / 4;
    let i = 4000 * (l + 1) / 1461001;
    let l = l - 1461 * i / 4 + 31;
    let j = 80 * l / 2447;
    let day = l - 2447 * j / 80;
    let l = j / 11;
    let month = j + 2 - 12 * l;
    let year = 100 * (n - 49) + i + l;
    (year as i32, month as u32, day as u32)
}
