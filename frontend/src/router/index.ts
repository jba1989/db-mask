import { createRouter, createWebHistory } from 'vue-router';

const routes = [
  {
    path: '/',
    name: 'Dashboard',
    component: () => import('@/views/Dashboard.vue'),
  },
  {
    path: '/scan-configure',
    name: 'ScanConfigure',
    component: () => import('@/views/ScanConfigurePage.vue'),
  },
  {
    path: '/execute',
    name: 'Execute',
    component: () => import('@/views/ExecutePage.vue'),
  },
  {
    path: '/docs',
    name: 'Docs',
    component: () => import('@/views/DocsPage.vue'),
  },
];

const router = createRouter({
  history: createWebHistory(),
  routes,
});

export default router;
