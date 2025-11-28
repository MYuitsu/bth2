mod bt2_clean_visual;
mod bt3_patterns;
mod report_markdown;
mod report_latex;
mod pdf_builder;

fn main() -> anyhow::Result<()> {
    println!("=== Bài tập 2 ===");
    bt2_clean_visual::run_bt2()?;

    println!("=== Bài tập 3 ===");
    bt3_patterns::run_bt3()?;

    println!("=== Sinh Markdown ===");
    report_markdown::generate_markdown()?;

    println!("=== Sinh LaTeX ===");
    report_latex::generate_latex_report()?;

    println!("=== Xuất PDF bằng TeX Live ===");
    pdf_builder::build_pdf()?;

    println!("DONE!");
    Ok(())
}
