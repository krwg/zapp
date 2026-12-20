import { useState } from 'react'
import { FolderOpen, RefreshCw } from 'lucide-react'
import { UpdateCard } from '@/components/domain/UpdateCard/UpdateCard'
import { PageHeader } from '@/components/layout/PageHeader/PageHeader'
import { Button } from '@/components/ui/Button/Button'
import { Dialog } from '@/components/ui/Dialog/Dialog'
import { Hint } from '@/components/ui/Hint/Hint'
import { useAppState } from '@/context/AppStateContext'
import { useLocale } from '@/context/LocaleContext'
import { formatVersion } from '@/utils/version'
import styles from './UpdatesPage.module.css'

export function UpdatesPage() {
  const { updatesLive, checkUpdates, updateChannel, importEnginePack, busy, snapshot } =
    useAppState()
  const { t } = useLocale()
  const [pending, setPending] = useState<'update' | 'import' | null>(null)

  const bypassLive =
    snapshot?.connection.status === 'running' || snapshot?.connection.status === 'starting'

  const hintBody = snapshot
    ? `${t('hints.updatesBody')} ${t('home.appVersion')} ${formatVersion(snapshot.system.appVersion)}, ${t('home.engineVersion')} ${snapshot.system.engineVersion}.`
    : t('hints.updatesBody')

  const runEngineUpdate = () => {
    void updateChannel('engine')
  }

  const runImport = () => {
    void importEnginePack()
  }

  const requestEngineUpdate = () => {
    if (bypassLive) {
      setPending('update')
      return
    }
    runEngineUpdate()
  }

  const requestImport = () => {
    if (bypassLive) {
      setPending('import')
      return
    }
    runImport()
  }

  const confirmPending = () => {
    const action = pending
    setPending(null)
    if (action === 'update') runEngineUpdate()
    if (action === 'import') runImport()
  }

  return (
    <div>
      <PageHeader
        title={t('updates.title')}
        description={t('updates.description')}
        titleAddon={
          <Hint
            label={t('hints.updatesLabel')}
            title={t('hints.updatesTitle')}
            body={hintBody}
            wide
          />
        }
        actions={
          <>
            <Button
              size="sm"
              variant="ghost"
              onClick={requestImport}
              disabled={busy['update:engine']}
            >
              <FolderOpen size={14} />
              {t('updates.importZip')}
            </Button>
            <Button
              size="sm"
              variant="secondary"
              onClick={() => void checkUpdates()}
              disabled={busy['updates:check']}
            >
              <RefreshCw size={14} />
              {t('updates.check')}
            </Button>
          </>
        }
      />

      <div className={styles.stack}>
        {updatesLive
          .filter((channel) => channel.id !== 'strategies')
          .map((channel) => (
            <UpdateCard
              key={channel.id}
              channel={channel}
              busy={busy[`update:${channel.id}`] || busy['update:engine']}
              onUpdate={() => {
                if (channel.id === 'application') {
                  void updateChannel('application')
                  return
                }
                requestEngineUpdate()
              }}
            />
          ))}
      </div>

      <Dialog
        open={pending !== null}
        title={
          pending === 'import'
            ? t('updates.stopBeforeImportTitle')
            : t('updates.stopBeforeUpdateTitle')
        }
        description={
          pending === 'import'
            ? t('updates.stopBeforeImportBody')
            : t('updates.stopBeforeUpdateBody')
        }
        onClose={() => setPending(null)}
        footer={
          <>
            <Button size="sm" variant="ghost" onClick={() => setPending(null)}>
              {t('common.cancel')}
            </Button>
            <Button size="sm" variant="primary" onClick={confirmPending}>
              {t('updates.stopBeforeUpdateConfirm')}
            </Button>
          </>
        }
      />
    </div>
  )
}
