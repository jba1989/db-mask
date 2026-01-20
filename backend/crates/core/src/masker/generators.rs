use fake::faker::name::raw::*;
use fake::locales::EN;
use fake::Fake;
use rand::Rng;

/// 中文姓名產生器
pub struct ChineseNameGenerator;

impl ChineseNameGenerator {
    pub fn generate() -> String {
        // 常見台灣姓氏
        let surnames = [
            "陳", "林", "黃", "張", "李", "王", "吳", "劉", "蔡", "楊",
            "許", "鄭", "謝", "郭", "洪", "曾", "邱", "廖", "賴", "周",
        ];

        // 常見名字
        let given_names_male = [
            "建宏", "志明", "家豪", "俊傑", "冠廷", "柏宇", "宗翰", "承翰",
            "冠霖", "宇軒", "志豪", "俊宏", "文彬", "明哲", "偉傑", "嘉宏",
        ];

        let given_names_female = [
            "怡君", "雅婷", "淑芬", "美玲", "秀英", "佳穎", "雅雯", "詩涵",
            "欣怡", "品妤", "宜庭", "佳蓉", "思穎", "筱萱", "婷婷", "玉婷",
        ];

        let mut rng = rand::thread_rng();
        let surname = surnames[rng.gen_range(0..surnames.len())];

        // 隨機選擇男女名
        let given_name = if rng.gen_bool(0.5) {
            given_names_male[rng.gen_range(0..given_names_male.len())]
        } else {
            given_names_female[rng.gen_range(0..given_names_female.len())]
        };

        format!("{}{}", surname, given_name)
    }
}

/// 英文姓名產生器
pub struct EnglishNameGenerator;

impl EnglishNameGenerator {
    pub fn generate() -> String {
        Name(EN).fake()
    }
}

/// 台灣手機號碼產生器
pub struct TwPhoneGenerator;

impl TwPhoneGenerator {
    pub fn generate() -> String {
        let mut rng = rand::thread_rng();
        format!(
            "09{:02}-{:03}-{:03}",
            rng.gen_range(0..100),
            rng.gen_range(0..1000),
            rng.gen_range(0..1000)
        )
    }
}

/// 台灣地址產生器
pub struct TwAddressGenerator;

impl TwAddressGenerator {
    pub fn generate() -> String {
        let cities = [
            "台北市", "新北市", "桃園市", "台中市", "台南市", "高雄市",
            "基隆市", "新竹市", "嘉義市", "新竹縣", "苗栗縣", "彰化縣",
            "南投縣", "雲林縣", "嘉義縣", "屏東縣", "宜蘭縣", "花蓮縣",
            "台東縣", "澎湖縣", "金門縣", "連江縣",
        ];

        let districts = [
            "中正區", "大同區", "中山區", "松山區", "大安區", "萬華區",
            "信義區", "士林區", "北投區", "內湖區", "南港區", "文山區",
            "板橋區", "三重區", "中和區", "永和區", "新莊區", "新店區",
            "樹林區", "鶯歌區", "三峽區", "淡水區", "汐止區", "瑞芳區",
        ];

        let roads = [
            "中山路", "中正路", "民族路", "民生路", "民權路", "中華路",
            "忠孝路", "信義路", "和平路", "仁愛路", "復興路", "建國路",
            "光復路", "南京路", "八德路", "羅斯福路", "敦化路", "承德路",
        ];

        let mut rng = rand::thread_rng();
        let city = cities[rng.gen_range(0..cities.len())];
        let district = districts[rng.gen_range(0..districts.len())];
        let road = roads[rng.gen_range(0..roads.len())];
        let section = rng.gen_range(1..6);
        let number = rng.gen_range(1..500);
        let floor = rng.gen_range(1..15);

        format!("{}{}{}{}段{}號{}樓", city, district, road, section, number, floor)
    }
}

/// Email 產生器
pub struct EmailGenerator;

impl EmailGenerator {
    pub fn generate() -> String {
        let domains = ["gmail.com", "yahoo.com.tw", "outlook.com", "hotmail.com"];
        let mut rng = rand::thread_rng();
        let domain = domains[rng.gen_range(0..domains.len())];
        let username: String = (0..10)
            .map(|_| rng.sample(rand::distributions::Alphanumeric) as char)
            .collect();

        format!("{}@{}", username.to_lowercase(), domain)
    }
}

/// 台灣身分證字號產生器
pub struct TwIdGenerator;

impl TwIdGenerator {
    pub fn generate() -> String {
        let letters = [
            'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J',
            'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T',
            'U', 'V', 'W', 'X', 'Y', 'Z',
        ];

        let mut rng = rand::thread_rng();
        let first_letter = letters[rng.gen_range(0..letters.len())];
        let gender = if rng.gen_bool(0.5) { 1 } else { 2 };

        // 產生 7 個隨機數字
        let digits: Vec<u8> = (0..7).map(|_| rng.gen_range(0..10)).collect();

        // 計算檢查碼
        let letter_value = (first_letter as u8 - b'A') + 10;
        let letter_values = [letter_value / 10, letter_value % 10];

        let weights = [1u32, 9, 8, 7, 6, 5, 4, 3, 2, 1];
        let mut sum = letter_values[0] as u32 * weights[0] + letter_values[1] as u32 * weights[1];
        sum += gender as u32 * weights[2];

        for (i, digit) in digits.iter().enumerate() {
            sum += *digit as u32 * weights[i + 3];
        }

        let checksum = (10 - (sum % 10)) % 10;

        format!(
            "{}{}{}",
            first_letter,
            gender,
            digits.iter().map(|d| d.to_string()).collect::<String>() + &checksum.to_string()
        )
    }
}

/// 信用卡號產生器（符合 Luhn 算法）
pub struct CreditCardGenerator;

impl CreditCardGenerator {
    pub fn generate() -> String {
        let mut rng = rand::thread_rng();

        // Visa 卡號以 4 開頭
        let mut digits: Vec<u8> = vec![4];

        // 產生 14 個隨機數字
        for _ in 0..14 {
            digits.push(rng.gen_range(0..10));
        }

        // 計算 Luhn 檢查碼
        let checksum = Self::luhn_checksum(&digits);
        digits.push(checksum);

        // 格式化為 XXXX-XXXX-XXXX-XXXX
        format!(
            "{}-{}-{}-{}",
            digits[0..4].iter().map(|d| d.to_string()).collect::<String>(),
            digits[4..8].iter().map(|d| d.to_string()).collect::<String>(),
            digits[8..12].iter().map(|d| d.to_string()).collect::<String>(),
            digits[12..16].iter().map(|d| d.to_string()).collect::<String>()
        )
    }

    fn luhn_checksum(digits: &[u8]) -> u8 {
        let mut sum = 0;
        let parity = digits.len() % 2;

        for (i, &digit) in digits.iter().enumerate() {
            let mut d = digit;
            if i % 2 == parity {
                d *= 2;
                if d > 9 {
                    d -= 9;
                }
            }
            sum += d;
        }

        (10 - (sum % 10)) % 10
    }
}

/// 日期產生器
pub struct DateGenerator;

impl DateGenerator {
    pub fn generate(start_year: i32, end_year: i32) -> String {
        let mut rng = rand::thread_rng();
        let year = rng.gen_range(start_year..=end_year);
        let month = rng.gen_range(1..=12);
        let day = rng.gen_range(1..=28); // 簡化處理，避免月份天數問題

        format!("{:04}-{:02}-{:02}", year, month, day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chinese_name() {
        let name = ChineseNameGenerator::generate();
        assert!(!name.is_empty());
        println!("中文姓名: {}", name);
    }

    #[test]
    fn test_tw_phone() {
        let phone = TwPhoneGenerator::generate();
        assert!(phone.starts_with("09"));
        println!("手機: {}", phone);
    }

    #[test]
    fn test_tw_address() {
        let addr = TwAddressGenerator::generate();
        assert!(!addr.is_empty());
        println!("地址: {}", addr);
    }

    #[test]
    fn test_email() {
        let email = EmailGenerator::generate();
        assert!(email.contains('@'));
        println!("Email: {}", email);
    }

    #[test]
    fn test_tw_id() {
        let id = TwIdGenerator::generate();
        assert_eq!(id.len(), 10);
        println!("身分證: {}", id);
    }

    #[test]
    fn test_credit_card() {
        let card = CreditCardGenerator::generate();
        assert!(card.starts_with('4'));
        println!("信用卡: {}", card);
    }

    #[test]
    fn test_date() {
        let date = DateGenerator::generate(1980, 2000);
        assert!(!date.is_empty());
        println!("日期: {}", date);
    }
}
