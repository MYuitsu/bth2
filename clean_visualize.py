import argparse
import os

import matplotlib.pyplot as plt
import pandas as pd


def clean_data(df: pd.DataFrame) -> pd.DataFrame:
    df = df.copy()
    df.columns = [col.strip() for col in df.columns]

    if "gender" in df.columns:
        df["gender"] = df["gender"].astype(str).str.strip().str.title()
        df.loc[df["gender"].isin(["", "Nan", "None"]), "gender"] = pd.NA

    numeric_cols = [col for col in ["age", "score", "hours_study"] if col in df.columns]
    for col in numeric_cols:
        df[col] = pd.to_numeric(df[col], errors="coerce")

    required_cols = [col for col in ["age", "gender", "score", "hours_study"] if col in df.columns]
    if required_cols:
        df = df.dropna(subset=required_cols)

    dedupe_subset = [col for col in ["age", "gender", "score", "hours_study"] if col in df.columns]
    if dedupe_subset:
        df = df.drop_duplicates(subset=dedupe_subset, keep="first")

    return df


def plot_bar_avg_score_by_gender(df: pd.DataFrame, output_path: str) -> pd.Series:
    gender_avg = df.groupby("gender")["score"].mean().sort_values(ascending=False)

    plt.figure(figsize=(6, 4))
    gender_avg.plot(kind="bar", color=["#4c78a8", "#f58518"])
    plt.title("Diem trung binh theo gioi tinh")
    plt.xlabel("Gioi tinh")
    plt.ylabel("Diem trung binh")
    plt.tight_layout()
    plt.savefig(output_path, dpi=150)
    plt.close()

    return gender_avg


def plot_line_score_by_hours(df: pd.DataFrame, output_path: str) -> pd.Series:
    df = df.copy()
    df["hours_bin"] = df["hours_study"].round(1)
    hours_avg = df.groupby("hours_bin")["score"].mean().sort_index()

    plt.figure(figsize=(6, 4))
    plt.plot(hours_avg.index, hours_avg.values, marker="o", color="#54a24b")
    plt.title("Diem trung binh theo so gio hoc")
    plt.xlabel("So gio hoc (lam tron 0.1)")
    plt.ylabel("Diem trung binh")
    plt.grid(True, linestyle="--", alpha=0.4)
    plt.tight_layout()
    plt.savefig(output_path, dpi=150)
    plt.close()

    return hours_avg


def build_insights(gender_avg: pd.Series, corr_value: float) -> list[str]:
    insights = []

    if not gender_avg.empty:
        top_gender = gender_avg.idxmax()
        bottom_gender = gender_avg.idxmin()
        gap = gender_avg.max() - gender_avg.min()
        insights.append(
            f"Diem trung binh nhom {top_gender} cao hon nhom {bottom_gender} khoang {gap:.1f} diem."
        )

    if pd.notna(corr_value):
        trend = "tang" if corr_value > 0 else "giam"
        insights.append(
            f"Diem va so gio hoc co xu huong {trend} (he so tuong quan {corr_value:.2f})."
        )

    return insights


def main() -> None:
    parser = argparse.ArgumentParser(description="Lam sach du lieu va truc quan hoa.")
    parser.add_argument("--input", default="survey.csv", help="Duong dan file CSV hoac Excel.")
    parser.add_argument("--output-dir", default="images", help="Thu muc luu bieu do.")
    parser.add_argument("--cleaned-output", default="survey_cleaned.csv", help="File CSV sau khi lam sach.")
    args = parser.parse_args()

    if args.input.lower().endswith((".xlsx", ".xls")):
        df_raw = pd.read_excel(args.input)
    else:
        df_raw = pd.read_csv(args.input)

    df_clean = clean_data(df_raw)
    df_clean.to_csv(args.cleaned_output, index=False)

    required = {"gender", "score", "hours_study"}
    missing = required - set(df_clean.columns)
    if missing:
        raise ValueError(f"Thieu cot bat buoc: {', '.join(sorted(missing))}")

    os.makedirs(args.output_dir, exist_ok=True)
    bar_path = os.path.join(args.output_dir, "avg_score_by_gender.png")
    line_path = os.path.join(args.output_dir, "avg_score_by_hours.png")

    gender_avg = plot_bar_avg_score_by_gender(df_clean, bar_path)
    _ = plot_line_score_by_hours(df_clean, line_path)

    corr_value = df_clean["hours_study"].corr(df_clean["score"])
    insights = build_insights(gender_avg, corr_value)

    print("Da luu file lam sach:", args.cleaned_output)
    print("Da luu bieu do:", bar_path)
    print("Da luu bieu do:", line_path)
    print("Nhan xet:")
    for idx, insight in enumerate(insights, start=1):
        print(f"{idx}. {insight}")


if __name__ == "__main__":
    main()
