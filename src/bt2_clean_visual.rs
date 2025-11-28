use anyhow::Result;
use polars::prelude::*;
use plotters::prelude::*;

pub fn run_bt2() -> Result<()> {
    // Load CSV
    let df0 = CsvReadOptions::default()
        .with_has_header(true)
        .try_into_reader_with_file_path(Some("survey.csv".into()))?
        .finish()?;

    // Drop nulls
    let colnames: Vec<String> = df0.get_column_names().into_iter().map(|s| s.to_string()).collect();
    let df1 = df0.drop_nulls(Some(&colnames))?;

    // Unique — MUST call instance method, not DataFrame::unique
    let df = df1.unique_stable(
        None::<&[String]>,
        UniqueKeepStrategy::First,
        None,
    )?;
    // Group
    let grouped = df
        .clone()
        .lazy()
        .group_by([col("gender")])
        .agg([col("age").mean().alias("mean_age")])
        .collect()?;

    let genders: Vec<String> = grouped
        .column("gender")?
        .str()?
        .into_iter()
        .map(|v| v.unwrap().to_string())
        .collect();

    let ages: Vec<f64> = grouped
        .column("mean_age")?
        .f64()?
        .into_no_null_iter()
        .collect();

    draw_bar(&genders, &ages, "bt2_age_by_gender.png")?;

    // hours vs score
    // Ensure numeric columns are Float64. CSV might contain integers for `score` so
    // cast to Float64 to make downstream plotting work consistently.
    let hours: Vec<f64> = df
        .column("hours_study")?
        .cast(&DataType::Float64)?
        .f64()?
        .into_no_null_iter()
        .collect();

    let scores: Vec<f64> = df
        .column("score")?
        .cast(&DataType::Float64)?
        .f64()?
        .into_no_null_iter()
        .collect();

    draw_line(&hours, &scores, "bt2_hours_vs_score.png")?;

    Ok(())
}

fn draw_bar(labels: &[String], values: &[f64], filename: &str) -> Result<()> {
    let root = BitMapBackend::new(filename, (900, 600)).into_drawing_area();
    root.fill(&WHITE)?;

    let max_y = values.iter().cloned().fold(0.0, f64::max) * 1.2;

    let mut chart = ChartBuilder::on(&root)
        .caption("Age by Gender", ("sans-serif", 24))
        .build_cartesian_2d(0..labels.len(), 0.0..max_y)?;

    chart.configure_mesh().draw()?;

    for (i, v) in values.iter().enumerate() {
        chart.draw_series(std::iter::once(Rectangle::new(
            [(i, 0.0), (i + 1, *v)],
            BLUE.filled(),
        )))?;
    }

    Ok(())
}

fn draw_line(x: &[f64], y: &[f64], filename: &str) -> Result<()> {
    let root = BitMapBackend::new(filename, (900, 600)).into_drawing_area();
    root.fill(&WHITE)?;

    let max_x = x.iter().cloned().fold(0.0, f64::max);
    let max_y = y.iter().cloned().fold(0.0, f64::max);

    let mut chart = ChartBuilder::on(&root)
        .caption("Hours vs Score", ("sans-serif", 24))
        .build_cartesian_2d(0.0..max_x, 0.0..max_y)?;

    chart.configure_mesh().draw()?;

    chart.draw_series(LineSeries::new(
        x.iter().cloned().zip(y.iter().cloned()),
        &RED,
    ))?;

    Ok(())
}
