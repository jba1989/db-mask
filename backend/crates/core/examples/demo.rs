use db_mask_core::masker::generators::*;

fn main() {
    println!("========================================");
    println!("  DB-Mask 假資料產生器展示");
    println!("========================================\n");

    println!("📝 中文姓名範例：");
    for _ in 0..5 {
        println!("  • {}", ChineseNameGenerator::generate());
    }

    println!("\n📞 台灣手機號碼：");
    for _ in 0..5 {
        println!("  • {}", TwPhoneGenerator::generate());
    }

    println!("\n📧 Email：");
    for _ in 0..5 {
        println!("  • {}", EmailGenerator::generate());
    }

    println!("\n🏠 台灣地址：");
    for _ in 0..3 {
        println!("  • {}", TwAddressGenerator::generate());
    }

    println!("\n🆔 台灣身分證字號：");
    for _ in 0..5 {
        println!("  • {}", TwIdGenerator::generate());
    }

    println!("\n💳 信用卡號（符合 Luhn 演算法）：");
    for _ in 0..3 {
        println!("  • {}", CreditCardGenerator::generate());
    }

    println!("\n📅 生日（1980-2000）：");
    for _ in 0..5 {
        println!("  • {}", DateGenerator::generate(1980, 2000));
    }

    println!("\n✓ 所有假資料都符合真實格式！");
}
