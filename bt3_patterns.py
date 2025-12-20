import argparse
import os

import matplotlib.pyplot as plt
import pandas as pd


def plot_bar_year(df: pd.DataFrame, year: int, output_path: str) -> pd.Series:
    year_df = df[df["year"] == year]
    if year_df.empty:
        raise ValueError(f"Khong tim thay du lieu cho nam {year}.")

    gdp_by_country = year_df.groupby("country")["gdp"].mean().sort_values(ascending=False)

    plt.figure(figsize=(7, 4))
    gdp_by_country.plot(kind="bar", color="#4c78a8")
    plt.title(f"GDP theo quoc gia nam {year}")
    plt.xlabel("Quoc gia")
    plt.ylabel("GDP (ty USD)")
    plt.tight_layout()
    plt.savefig(output_path, dpi=150)
    plt.close()

    return gdp_by_country


def plot_trend(df: pd.DataFrame, output_path: str) -> None:
    pivot = df.pivot_table(index="year", columns="country", values="gdp", aggfunc="mean")

    plt.figure(figsize=(7, 4))
    for country in pivot.columns:
        plt.plot(pivot.index, pivot[country], marker="o", linewidth=1.5, label=country)

    plt.title("Xu huong GDP theo thoi gian")
    plt.xlabel("Nam")
    plt.ylabel("GDP (ty USD)")
    plt.legend(ncol=2, fontsize=8, frameon=False)
    plt.grid(True, linestyle="--", alpha=0.4)
    plt.tight_layout()
    plt.savefig(output_path, dpi=150)
    plt.close()


def main() -> None:
    parser = argparse.ArgumentParser(description="Ve bieu do phat hien mau GDP.")
    parser.add_argument("--input", default="worldbank_gdp.csv", help="Duong dan file CSV.")
    parser.add_argument("--bar-year", type=int, default=2020, help="Nam ve bieu do cot.")
    parser.add_argument("--output-dir", default=".", help="Thu muc luu bieu do.")
    args = parser.parse_args()

    df = pd.read_csv(args.input)
    df.columns = [col.strip().lower() for col in df.columns]
    required = {"country", "year", "gdp"}
    missing = required - set(df.columns)
    if missing:
        raise ValueError(f"Thieu cot bat buoc: {', '.join(sorted(missing))}")

    df["year"] = pd.to_numeric(df["year"], errors="coerce").astype("Int64")
    df["gdp"] = pd.to_numeric(df["gdp"], errors="coerce")
    df = df.dropna(subset=["country", "year", "gdp"])

    os.makedirs(args.output_dir, exist_ok=True)
    bar_path = os.path.join(args.output_dir, f"bt3_gdp_{args.bar_year}.png")
    trend_path = os.path.join(args.output_dir, "bt3_gdp_trend.png")

    plot_bar_year(df, args.bar_year, bar_path)
    plot_trend(df, trend_path)

    print("Da luu bieu do:", bar_path)
    print("Da luu bieu do:", trend_path)


if __name__ == "__main__":
    main()
