use anyhow::Result;
use polars::prelude::*;
use plotters::prelude::*;

pub fn run_bt3() -> Result<()> {
    let df = CsvReadOptions::default()
        .with_has_header(true)
        .try_into_reader_with_file_path(Some("worldbank_gdp.csv".into()))?
        .finish()?;

    // trend by year
    let trend = df
        .clone()
        .lazy()
        .group_by([col("year")])
        .agg([col("gdp").mean().alias("mean_gdp")])
        .collect()?;

    // Cast year to Int32 (CSV integers are read as i64 by default) and ensure mean_gdp is Float64
    let years: Vec<i32> = trend
        .column("year")?
        .cast(&DataType::Int32)?
        .i32()?
        .into_no_null_iter()
        .collect();

    let mean_gdp: Vec<f64> = trend.column("mean_gdp")?.f64()?.into_no_null_iter().collect();

    draw_trend(&years, &mean_gdp, "bt3_gdp_trend.png")?;

    // GDP 2020
    let g2020 = df
        .lazy()
        .filter(col("year").eq(lit(2020)))
        .collect()?;

    let countries: Vec<String> = g2020.column("country")?.str()?.into_iter()
        .map(|v| v.unwrap().to_string())
        .collect();

    // gdp values are integers in CSV, cast to Float64 for plotting
    let gdp2020: Vec<f64> = g2020
        .column("gdp")?
        .cast(&DataType::Float64)?
        .f64()?
        .into_no_null_iter()
        .collect();

    draw_bar(&countries, &gdp2020, "bt3_gdp_2020.png")?;

    Ok(())
}

fn draw_trend(x: &[i32], y: &[f64], file: &str) -> Result<()> {
    let root = BitMapBackend::new(file, (900, 600)).into_drawing_area();
    root.fill(&WHITE)?;

    let min_x = *x.first().unwrap();
    let max_x = *x.last().unwrap();
    let max_y = y.iter().cloned().fold(0.0, f64::max);

    let mut chart = ChartBuilder::on(&root)
        .caption("GDP Trend", ("sans-serif", 24))
        .build_cartesian_2d(min_x..max_x, 0.0..max_y)?;

    chart.configure_mesh().draw()?;
    chart.draw_series(LineSeries::new(
        x.iter().cloned().zip(y.iter().cloned()),
        BLUE,
    ))?;

    Ok(())
}

fn draw_bar(labels: &[String], values: &[f64], file: &str) -> Result<()> {
    let root = BitMapBackend::new(file, (900, 600)).into_drawing_area();
    root.fill(&WHITE)?;

    let max_y = values.iter().cloned().fold(0.0, f64::max) * 1.2;
    let mut chart = ChartBuilder::on(&root)
        .caption("GDP 2020", ("sans-serif", 24))
        .build_cartesian_2d(0..labels.len(), 0.0..max_y)?;

    chart.configure_mesh().draw()?;

    for (i, v) in values.iter().enumerate() {
        chart.draw_series(std::iter::once(Rectangle::new(
            [(i, 0.0), (i + 1, *v)],
            RED.filled(),
        )))?;
    }

    Ok(())
}
