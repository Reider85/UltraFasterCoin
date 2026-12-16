import { render } from 'solid-js/web';
import { App } from './App';
import { t } from './i18n';
import { locale } from './state';
import './styles.css';

const root = document.getElementById('root');
if (root === null) {
  throw new Error(t(locale(), 'common.error'));
}

render(() => <App />, root);
