mod commands;

use clap::{Parser, Subcommand};
use anyhow::Result;
use tracing_subscriber;

#[derive(Parser)]
#[command(name = "db-mask")]
#[command(about = "資料庫遮罩工具 - 保護機敏資料", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// 啟用詳細輸出
    #[arg(short, long, global = true)]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// 掃描資料庫 schema
    Scan {
        /// 來源資料庫連線字串
        #[arg(short, long)]
        source: String,

        /// 輸出檔案路徑 (JSON)
        #[arg(short, long)]
        output: String,
    },

    /// 執行資料遮罩
    Mask {
        /// 來源資料庫連線字串
        #[arg(short, long)]
        source: String,

        /// 目標資料庫連線字串 (選填，與 --in-place 互斥)
        #[arg(short, long, conflicts_with = "in_place")]
        target: Option<String>,

        /// 就地覆寫原資料庫 (危險！需確認)
        #[arg(long)]
        in_place: bool,

        /// 遮罩設定檔路徑 (JSON)
        #[arg(short, long)]
        config: String,
    },

    /// 匯出遮罩後的 SQL dump
    Dump {
        /// 來源資料庫連線字串
        #[arg(short, long)]
        source: String,

        /// 遮罩設定檔路徑 (JSON)
        #[arg(short, long)]
        config: String,

        /// 輸出 SQL 檔案路徑
        #[arg(short, long)]
        output: String,
    },

    /// 偵測機敏欄位
    Detect {
        /// 資料庫連線字串
        #[arg(short, long)]
        source: String,

        /// 輸出檔案路徑 (JSON)
        #[arg(short, long)]
        output: Option<String>,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // 設定日誌
    if cli.verbose {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::DEBUG)
            .init();
    } else {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .init();
    }

    // 執行命令
    match cli.command {
        Commands::Scan { source, output } => {
            commands::scan::execute(&source, &output).await?;
        }
        Commands::Mask {
            source,
            target,
            in_place,
            config,
        } => {
            commands::mask::execute(&source, target.as_deref(), in_place, &config).await?;
        }
        Commands::Dump {
            source,
            config,
            output,
        } => {
            commands::dump::execute(&source, &config, &output).await?;
        }
        Commands::Detect { source, output } => {
            commands::detect::execute(&source, output.as_deref()).await?;
        }
    }

    Ok(())
}
