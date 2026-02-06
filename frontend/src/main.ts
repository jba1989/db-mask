import { createApp } from 'vue';
import Antd from 'ant-design-vue';
import 'ant-design-vue/dist/reset.css';
import './style.css';
import './assets/brand.css';
import App from './App.vue';
import router from './router';
import i18n from './i18n';

const app = createApp(App);

app.use(router);
app.use(Antd);
app.use(i18n);

app.mount('#app');
