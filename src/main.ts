import { createApp } from 'vue'
import { createPinia } from 'pinia'
import App from './App.vue'
import { useProfilesStore } from './stores/profiles'
import router from './router'
import 'element-plus/theme-chalk/dark/css-vars.css'
import './styles/main.css'

// 应用入口：挂载 Vue、Pinia、路由
const app = createApp(App)
app.use(createPinia())
useProfilesStore() // 启动时迁移旧版明文历史记录
app.use(router)
app.mount('#app')
