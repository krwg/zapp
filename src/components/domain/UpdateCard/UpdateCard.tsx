import { useState, type MouseEvent } from 'react'
import { ChevronDown, Download, ExternalLink } from 'lucide-react'
import { Button } from '@/components/ui/Button/Button'
import { Markdown, markdownPreview } from '@/components/ui/Markdown/Markdown'
import { ProgressBar } from '@/components/ui/ProgressBar/ProgressBar'
import { StatusBadge, type StatusTone } from '@/components/ui/StatusBadge/StatusBadge'
import { useLocale } from '@/context/LocaleContext'
import type { MessageKey } from '@/i18n'
import type { UpdateChannel, UpdateChannelStatus } from '@/types'
import { formatRelative } from '@/utils/format'
import { openExternal } from '@/utils/openExternal'
import { formatVersion } from '@/utils/version'
import styles from './UpdateCard.module.css'

interface UpdateCardProps {
  channel: UpdateChannel
  busy?: boolean
  onUpdate: () => void
}

function channelCopy(
  id: UpdateChannel['id'],
  t: (key: MessageKey) => string,
): { title: string; description: string } {
  switch (id) {
    case 'application':
      return {
        title: t('updates.channels.application'),
        description: t('updates.channels.applicationDesc'),
      }
    case 'engine':
      return {
        title: t('updates.channels.engine'),
        description: t('updates.channels.engineDesc'),
      }
    case 'strategies':
      return {
        title: t('updates.channels.engine'),
        description: t('updates.channels.engineDesc'),
      }
  }
}

function statusMeta(
  status: UpdateChannelStatus,
  t: (key: MessageKey) => string,
): { label: string; tone: StatusTone; pulse?: boolean } {
  switch (status) {
    case 'up_to_date':
      return { label: t('status.upToDate'), tone: 'success' }
    case 'available':
      return { label: t('status.updateAvailable'), tone: 'warning' }
    case 'downloading':
      return { label: t('status.downloading'), tone: 'neutral', pulse: true }
    case 'installing':
      return { label: t('status.installing'), tone: 'neutral', pulse: true }
    case 'error':
      return { label: t('status.error'), tone: 'error' }
  }
}

function displayVer(id: UpdateChannel['id'], version: string): string {
  return id === 'application' ? formatVersion(version) : version
}

function defaultRepoUrl(id: UpdateChannel['id']): string {
  return id === 'application'
    ? 'https://github.com/krwg/zapp/releases'
    : 'https://github.com/Flowseal/zapret-discord-youtube/releases'
}

export function UpdateCard({ channel, busy, onUpdate }: UpdateCardProps) {
  const { t, locale } = useLocale()
  const isError = channel.status === 'error'
  
  const [openNotes, setOpenNotes] = useState(false)
  const meta = statusMeta(channel.status, t)
  const copy = channelCopy(channel.id, t)
  const inProgress = channel.status === 'downloading' || channel.status === 'installing'
  const notes = channel.releaseNotes?.trim() ?? ''
  const errorText = channel.lastError?.trim() || (isError ? notes : '')
  const hasNotes = Boolean(notes) && (!isError || Boolean(channel.lastError))
  const repoUrl = channel.htmlUrl?.trim() || defaultRepoUrl(channel.id)
  const canUpdate =
    !busy &&
    !inProgress &&
    channel.status !== 'up_to_date' &&
    (channel.status === 'available' || channel.status === 'error')

  const openRepo = (e: MouseEvent) => {
    e.preventDefault()
    void openExternal(repoUrl)
  }

  return (
    <section className={styles.card}>
      <div className={styles.header}>
        <div>
          <h3 className={styles.title}>{copy.title}</h3>
          <p className={styles.description}>{copy.description}</p>
        </div>
        <StatusBadge label={meta.label} tone={meta.tone} pulse={meta.pulse} />
      </div>

      <div className={styles.versions}>
        <div className={styles.box}>
          <div className={styles.boxLabel}>{t('updates.current')}</div>
          <div className={styles.boxValue}>{displayVer(channel.id, channel.currentVersion)}</div>
        </div>
        <div className={styles.box}>
          <div className={styles.boxLabel}>{t('updates.latest')}</div>
          <div className={styles.boxValue}>{displayVer(channel.id, channel.latestVersion)}</div>
        </div>
      </div>

      {errorText ? (
        <div className={styles.errorBlock}>
          <p className={styles.errorTitle}>{t('status.error')}</p>
          <p className={styles.errorBody}>{errorText}</p>
        </div>
      ) : null}

      {hasNotes ? (
        <div className={styles.notesBlock}>
          <button
            type="button"
            className={styles.notesToggle}
            onClick={() => setOpenNotes((v) => !v)}
            aria-expanded={openNotes}
          >
            <span>{t('updates.releaseNotes')}</span>
            <ChevronDown
              size={16}
              className={[styles.chevron, openNotes ? styles.chevronOpen : ''].join(' ')}
            />
          </button>
          {openNotes ? (
            <div className={styles.notesBody}>
              <Markdown source={notes} />
            </div>
          ) : (
            <p className={styles.notesPreview}>{markdownPreview(notes)}</p>
          )}
        </div>
      ) : (
        <p className={styles.notesPreview}>{t('updates.noNotes')}</p>
      )}

      <a className={styles.repoLink} href={repoUrl} rel="noreferrer" onClick={openRepo}>
        <ExternalLink size={14} />
        {t('updates.openGithub')}
      </a>

      {inProgress && (
        <ProgressBar
          value={channel.downloadProgress ?? 0}
          label={
            channel.status === 'installing' ? t('updates.installing') : t('updates.downloading')
          }
          indeterminate={channel.status === 'installing'}
        />
      )}

      <div className={styles.footer}>
        <span className={styles.checked}>
          {t('updates.checked')} {formatRelative(channel.lastCheckedAt, locale)}
        </span>
        <Button
          size="sm"
          variant={channel.status === 'available' || isError ? 'primary' : 'secondary'}
          onClick={onUpdate}
          disabled={!canUpdate}
        >
          <Download size={14} />
          {isError ? t('updates.retry') : t('updates.update')}
        </Button>
      </div>
    </section>
  )
}
