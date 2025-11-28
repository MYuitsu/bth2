use std::fs::File;
use std::io::Write;

pub fn generate_latex_report() -> std::io::Result<()> {
    let mut f = File::create("report.tex")?;

    let latex = r#"\documentclass[conference]{IEEEtran}

\usepackage{graphicx}
\usepackage{float}
\usepackage{amsmath}
\usepackage{hyperref}

\title{Data Cleaning and Pattern Detection using Rust Polars}

\author{
  Nguyen Thai Duy \\
  Master's Program - Advanced Digital Technology
}

\begin{document}

\maketitle

\begin{abstract}
This report presents two data analysis tasks implemented in Rust 2024 using the Polars library: 
(1) data cleaning and visualization of student survey data, and 
(2) pattern detection from an open dataset (World Bank GDP).
The project automatically generates Markdown, LaTeX, and PDF output.
\end{abstract}

\begin{IEEEkeywords}
Rust, Polars, Data Cleaning, Visualization, Machine Learning, GDP, IEEE Template
\end{IEEEkeywords}

\section{Introduction}
This project demonstrates how the Rust Polars library is used to perform data cleaning, 
visualization, and pattern detection. The report is automatically generated from Rust code.

\section{Task 2: Data Cleaning and Visualization}

\subsection{Dataset}
The dataset consists of 100 rows of student survey data including age, gender, study hours, and self-reported score.

\subsection{Data Cleaning}
Missing values and duplicates were removed using Polars. Summary statistics were generated.

\subsection{Visualizations}

Fig.~\ref{fig:age} shows average age grouped by gender.  
Fig.~\ref{fig:study} shows the correlation between study hours and score.

\begin{figure}[H]
\centering
\includegraphics[width=0.45\textwidth]{bt2_bar_age.png}
\caption{Average age by gender}
\label{fig:age}
\end{figure}

\begin{figure}[H]
\centering
\includegraphics[width=0.45\textwidth]{bt2_line_score.png}
\caption{Relation between study hours and score}
\label{fig:study}
\end{figure}

\subsection{Findings}
\begin{itemize}
  \item Female students tend to have slightly higher average age.
  \item Study hours have a positive correlation with self-reported score.
\end{itemize}

\section{Task 3: Pattern Detection on World Bank GDP Data}

\subsection{Dataset}
The dataset includes GDP per capita values from 2000--2020 for 5 countries.

\subsection{Detected Patterns}
\begin{itemize}
  \item \textbf{Pattern 1:} Global GDP per capita increases steadily from 2000 to 2020.
  \item \textbf{Pattern 2:} There is a large economic gap between countries.
\end{itemize}

\begin{figure}[H]
\centering
\includegraphics[width=0.45\textwidth]{bt3_trend.png}
\caption{World average GDP per year}
\label{fig:gdp_trend}
\end{figure}

\begin{figure}[H]
\centering
\includegraphics[width=0.45\textwidth]{bt3_2020.png}
\caption{GDP per capita in 2020 by country}
\label{fig:gdp_2020}
\end{figure}

\subsection{Explanation}
GDP growth correlates with industrialization, technology adoption, and improved productivity.
Differences across countries reflect development level and economic structure.

\section{Conclusion}
Rust Polars provides a fast and robust workflow for real-world data analysis. 
Automated report generation with IEEE formatting ensures professional presentation.

\bibliographystyle{IEEEtran}
\begin{thebibliography}{1}

\bibitem{polars}
Polars: Rust DataFrame Library. \url{https://www.pola.rs}

\bibitem{worldbank}
World Bank Open Data. \url{https://data.worldbank.org}

\end{thebibliography}

\end{document}
"#;

    f.write_all(latex.as_bytes())?;
    Ok(())
}
