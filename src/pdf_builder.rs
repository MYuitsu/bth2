use std::process::Command;

pub fn build_pdf() -> anyhow::Result<()> {
    Command::new("pdflatex")
        .arg("report.tex")
        .status()?;
    Ok(())
}
