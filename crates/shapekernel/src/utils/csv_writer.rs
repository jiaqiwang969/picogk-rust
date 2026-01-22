use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

/// Simple CSV writer (ported from C# `CSVWriter`).
pub struct CsvWriter {
    filename: PathBuf,
    writer: BufWriter<std::fs::File>,
}

impl CsvWriter {
    pub fn new<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let filename = path.as_ref().to_path_buf();
        let file = std::fs::File::create(&filename)?;
        Ok(Self {
            filename,
            writer: BufWriter::new(file),
        })
    }

    pub fn add_line(&mut self, line: &str) -> std::io::Result<()> {
        writeln!(self.writer, "{}", line)
    }

    pub fn export_csv_file(&mut self) -> std::io::Result<()> {
        self.writer.flush()?;
        // Match C# behavior: best-effort log (requires Library::go).
        let _ = picogk::Library::log(format!("CSV Export: {} exported.", self.filename.display()));
        Ok(())
    }
}
