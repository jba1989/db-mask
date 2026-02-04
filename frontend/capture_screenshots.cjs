const { chromium } = require('playwright');

(async () => {
    const browser = await chromium.launch({
        args: ['--no-sandbox', '--disable-setuid-sandbox']
    });
    const page = await browser.newPage();

    // Use local dev server as db-masker-cl is not resolvable from terminal
    const baseUrl = 'http://localhost:5174';
    const timeout = 60000;

    // Set viewport to 1440x900 as per plan
    await page.setViewportSize({ width: 1440, height: 900 });

    try {
        console.log('Navigating to ' + baseUrl);
        // Ignore SSL errors if it's a local/self-signed cert
        await page.goto(`${baseUrl}/scan-configure`, { waitUntil: 'networkidle', timeout });

        // Handle potential basic auth or certificate warnings if needed
        // Assuming clean access for now.

        console.log('Waiting for ScanConfigurePage...');
        await page.waitForSelector('input[placeholder="localhost"]', { timeout });

        // Select MySQL type
        console.log('Selecting MySQL...');
        // Playwright selector strategies can be similar to Puppeteer
        // Click the select
        await page.click('xpath=//label[@title="Database Type"]/../..//div[contains(@class, "ant-select-selector")]');
        // Click MySQL option
        await page.click('div[title="MySQL"]');

        // Fill Host
        console.log('Filling Host...');
        await page.fill('input[placeholder="localhost"]', 'tpe1.clusters.zeabur.com');

        // Fill Port
        // If input[min="1"] exists and is visible.
        // Or use xpath
        const portParams = 'xpath=//label[@title="Port"]/../..//input';
        await page.fill(portParams, '20209');

        // Fill User
        await page.fill('input[placeholder="User"]', 'root');

        // Fill Password
        await page.fill('input[placeholder="Password"]', 'FZTvqN20RfgY6z9LG8Q5Dkoc71x4A3EW');

        // Fill DB Name
        await page.fill('input[placeholder="Database Name"]', 'zeabur');

        await page.waitForTimeout(1000);

        // Screenshot 1: Input Connection Info
        console.log('Taking screenshot 1...');
        await page.screenshot({ path: 'public/guide-1.png' });

        // Click Scan
        console.log('Clicking Scan...');
        await page.click('xpath=//button[contains(., "掃描資料庫")]');

        // Wait for Results
        console.log('Waiting for scan results...');
        await page.waitForSelector('.ant-table', { timeout: 30000 });
        await page.waitForTimeout(2000);

        // Screenshot 2: Scan Results
        console.log('Taking screenshot 2...');
        await page.screenshot({ path: 'public/guide-2.png' });

        // Click Auto Detect
        console.log('Clicking Auto Detect...');
        await page.click('xpath=//button[contains(., "自動偵測機敏欄位")]');

        // Wait for detection
        await page.waitForTimeout(3000);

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
