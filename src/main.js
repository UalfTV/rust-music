import App from './App.svelte';
import Wallpaper from './lib/Wallpaper.svelte';
import { isWallpaper } from './lib/wallpaper.js';
import { mount } from 'svelte';
import './styles/theme.css';
const app = mount(isWallpaper() ? Wallpaper : App, { target: document.getElementById('app') });
export default app;
