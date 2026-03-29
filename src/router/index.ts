import { createRouter, createWebHashHistory } from 'vue-router'

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: '/',
      name: 'game',
      component: () => import('@/views/GameView.vue'),
    },
  ],
})

export default router
