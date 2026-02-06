import { createI18n } from 'vue-i18n';
import zhTW from './locales/zh-TW.json';
import enUS from './locales/en-US.json';
import jaJP from './locales/ja-JP.json';

type MessageSchema = typeof zhTW;

const i18n = createI18n<[MessageSchema], 'zh-TW' | 'en-US' | 'ja-JP'>({
  legacy: false, // Usage with Composition API
  locale: 'zh-TW', // set locale
  fallbackLocale: 'zh-TW', // set fallback locale
  messages: {
    'zh-TW': zhTW,
    'en-US': enUS,
    'ja-JP': jaJP
  }
});

export default i18n;
