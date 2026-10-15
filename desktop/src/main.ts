import { mount } from 'svelte';
import App from './App.svelte';
import './style.css';
import { followSystemAppearance } from './appearance';
const stopAppearance = followSystemAppearance();
if (import.meta.hot) import.meta.hot.dispose(stopAppearance);
mount(App, { target: document.getElementById('app')! });
