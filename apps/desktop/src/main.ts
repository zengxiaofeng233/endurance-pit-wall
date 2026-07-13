import { createApp } from 'vue'
import { createPinia } from 'pinia'
import { AllCommunityModule, ModuleRegistry } from 'ag-grid-community'
import 'ag-grid-community/styles/ag-grid.css'
import 'ag-grid-community/styles/ag-theme-quartz.css'
import './styles.css'
import App from './App.vue'

ModuleRegistry.registerModules([AllCommunityModule])
createApp(App).use(createPinia()).mount('#app')
