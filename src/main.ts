import { createApp } from 'vue'
import App from './App.vue'
import './styles/main.css'

/* Font Awesome */
import { library } from '@fortawesome/fontawesome-svg-core'
import { faHeart, faPlay, faMagnifyingGlass, faBars, faClockRotateLeft, faPlus, faMusic, faCircleInfo, faEllipsisVertical, faXmark, faCirclePlus, faBan, faRepeat, faTrashCan, faUpRightFromSquare } from '@fortawesome/free-solid-svg-icons'
import { FontAwesomeIcon } from '@fortawesome/vue-fontawesome'
library.add(faHeart, faPlay, faMagnifyingGlass, faBars, faClockRotateLeft, faPlus, faMusic, faCircleInfo, faEllipsisVertical, faXmark, faCirclePlus, faBan, faRepeat, faTrashCan, faUpRightFromSquare)

const app = createApp(App)
app.component('font-awesome-icon', FontAwesomeIcon)
app.mount('#app')
