import { Route, Router, type RouteSectionProps } from '@solidjs/router';
import { createEffect, type JSX } from 'solid-js';
import { Controls } from './components/Controls';
import { Nav } from './components/Nav';
import { t } from './i18n';
import { locale } from './state';
import { Batches } from './routes/Batches';
import { Certificates } from './routes/Certificates';
import { Home } from './routes/Home';
import { RoundDetail } from './routes/RoundDetail';
import { TransactionDetail } from './routes/TransactionDetail';
import { TxInspect } from './routes/TxInspect';
import { theme } from './state';

function Layout(props: RouteSectionProps): JSX.Element {
  createEffect(() => {
    document.documentElement.dataset.theme = theme();
    document.documentElement.lang = locale();
    document.title = `${t(locale(), 'app.title')} — ${t(locale(), 'app.stage0')}`;
  });

  return (
    <div class="app">
      <header class="header">
        <div>
          <p class="app-title">{t(locale(), 'app.title')}</p>
          <p>{t(locale(), 'app.stage0')}</p>
        </div>
        <Controls />
      </header>
      <Nav />
      <main class="content">{props.children}</main>
    </div>
  );
}

export function App(): JSX.Element {
  return (
    <Router root={Layout}>
      <Route path="/" component={Home} />
      <Route path="/round/:id" component={RoundDetail} />
      <Route path="/certs" component={Certificates} />
      <Route path="/batches" component={Batches} />
      <Route path="/tx/inspect" component={TxInspect} />
      <Route path="/tx/:id" component={TransactionDetail} />
    </Router>
  );
}
