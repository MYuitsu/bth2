use std::fs::File;
use std::io::Write;

pub fn generate_markdown() -> std::io::Result<()> {
    let mut f = File::create("report.md")?;

    writeln!(f, "# Báo cáo Bài Tập 2 + 3")?;
    writeln!(f, "## Bài tập 2: Data Cleaning & Visualization")?;
    writeln!(f, "- File: survey.csv")?;
    writeln!(f, "### Biểu đồ:")?;
    writeln!(f, "![Age](bt2_age_by_gender.png)")?;
    writeln!(f, "![Score](bt2_hours_vs_score.png)")?;

    writeln!(f, "## Bài tập 3: Pattern Detection")?;
    writeln!(f, "![Trend](bt3_gdp_trend.png)")?;
    writeln!(f, "![2020](bt3_gdp_2020.png)")?;

    Ok(())
}
