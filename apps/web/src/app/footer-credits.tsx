import { useTranslation } from 'react-i18next';
import styles from './footer-credits.module.css';

const SOURCE_HREF = `${__SYNESTIA_SOURCE_URL__}/tree/v${__SYNESTIA_VERSION__}`;

/** Sem prop para esconder o link: o código-fonte da versão em uso é obrigatório (AGPL-3.0). */
export function FooterCredits() {
  const { t } = useTranslation();
  return (
    <footer className={styles.root}>
      <p>
        {t('footer.version', { version: __SYNESTIA_VERSION__ })}
        {' · '}
        <a href={SOURCE_HREF} rel="noopener noreferrer" target="_blank">
          {t('footer.source')}
        </a>
      </p>
      <p>{t('footer.credit')}</p>
    </footer>
  );
}
