const puppeteer = require('puppeteer');

(async () => {
    const browser = await puppeteer.launch({
        args: ['--no-sandbox', '--disable-setuid-sandbox'],
        defaultViewport: { width: 1440, height: 900 }
    });
    const page = await browser.newPage();

    const baseUrl = 'http://localhost:5173';
    const timeout = 60000; // 60s timeout

    try {
        console.log('Navigating to ' + baseUrl);
        await page.goto(`${baseUrl}/scan-configure`, { waitUntil: 'networkidle0' });

        // Wait for the form
        await page.waitForSelector('input[placeholder="localhost"]', { timeout });

        // Select MySQL type
        // The default is PostgreSQL. We need to switch to MySQL.
        // Selector for DB Type: label="Database Type" -> Select
        // Ant Design Select is tricky (virtual list).
        // We can try to click the select trigger.
        console.log('Selecting MySQL...');
        // Find the select trigger. It's inside form item with label Database Type.
        // The value might be displayed in .ant-select-selection-item
        // Trigger is .ant-select-selector
        // Use xpath to be safe
        const typeSelect = await page.waitForSelector('xpath///label[@title="Database Type"]/../..//div[contains(@class, "ant-select-selector")]');
        await typeSelect.click();
        // Wait for dropdown options
        // Click MySQL
        const mysqlOption = await page.waitForSelector('div[title="MySQL"]'); // AntD option title usually matches content
        // Or look for text content
        // const mysqlOption = await page.waitForSelector('xpath///div[contains(@class, "ant-select-item-option-content") and text()="MySQL"]');
        await mysqlOption.click();

        // Wait for fields to update (Port might change to 3306)

        // Fill Host
        console.log('Filling Host...');
        const hostInput = await page.waitForSelector('input[placeholder="localhost"]');
        await hostInput.click({ clickCount: 3 });
        await hostInput.type('tpe1.clusters.zeabur.com');

        // Fill Port
        console.log('Filling Port...');
        // Port should be 3306 or we type 20209
        // Use xpath to find the input relative to label
        const portInput = await page.waitForSelector('xpath///label[@title="Port"]/../..//input');
        await portInput.click({ clickCount: 3 });
        await portInput.type('20209');

        // Fill User
        console.log('Filling User...');
        const userInput = await page.waitForSelector('input[placeholder="User"]');
        await userInput.click({ clickCount: 3 });
        await userInput.type('root');

        // Fill Password
        console.log('Filling Password...');
        const passInput = await page.waitForSelector('input[placeholder="Password"]');
        await passInput.click({ clickCount: 3 });
        await passInput.type('FZTvqN20RfgY6z9LG8Q5Dkoc71x4A3EW');

        // Fill DB Name
        console.log('Filling DB Name...');
        const dbInput = await page.waitForSelector('input[placeholder="Database Name"]');
        await dbInput.click({ clickCount: 3 });
        await dbInput.type('zeabur');

        await new Promise(r => setTimeout(r, 1000)); // wait for UI to settle

        // Screenshot 1: Input Connection Info
        console.log('Taking screenshot 1...');
        await page.screenshot({ path: 'public/guide-1.png' });

        // Click Scan
        console.log('Clicking Scan...');
        const scanBtn = await page.waitForSelector('xpath///button[contains(., "掃描資料庫")]');
        await scanBtn.click();

        // Wait for Results (table)
        console.log('Waiting for scan results...');
        await page.waitForSelector('.ant-table', { timeout: 30000 });
        await new Promise(r => setTimeout(r, 2000));

        // Screenshot 2: Scan Results
        console.log('Taking screenshot 2...');
        await page.screenshot({ path: 'public/guide-2.png' });

        // Click Auto Detect
        console.log('Clicking Auto Detect...');
        const detectBtn = await page.waitForSelector('xpath///button[contains(., "自動偵測機敏欄位")]');
        await detectBtn.click();

        // Wait for detection message or tag update
        await new Promise(r => setTimeout(r, 3000));

        // Screenshot 3: Auto Detect
        console.log('Taking screenshot 3...');
        await page.screenshot({ path: 'public/guide-3.png' });

        // Screenshot 4: Ready to Execute
        console.log('Taking screenshot 4...');
        await page.screenshot({ path: 'public/guide-4.png' });

        console.log('Done!');

    } catch (e) {
        console.error('Error:', e);
        process.exit(1);
    } finally {
        await browser.close();
    }
})();
