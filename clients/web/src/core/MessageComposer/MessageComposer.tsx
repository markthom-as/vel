import { useRef, useState, useCallback, useMemo, useEffect, type CSSProperties } from 'react';
import { loadCommandCompletion, submitAssistantEntry } from '../../data/chat';
import { contextualDraft, viewContextAttachment, VIEW_CONTEXT_DRAFT_MARKER, type ViewContextEnvelope } from '../../data/viewContext';
import { useSpeechRecognition } from '../../hooks/useSpeechRecognition';
import {
  type AssistantEntryAttachmentData,
  type AssistantEntryResponse,
  type CommandCompleteResponseData,
  type NowDockedInputIntentData,
  type AssistantEntryVoiceProvenanceData,
} from '../../types';
import type { ViewportSurface } from '../hooks/useViewportSurface';
import { cn } from '../cn';
import {
  ClipboardCheckIcon,
  CloseIcon,
  FileIcon,
  ImageIcon,
  MicIcon,
  PlusIcon,
  SendArrowIcon,
  SyncIcon,
} from '../Icons';
import { uiTheme } from '../Theme';

/** Browser STT session cap — pie + auto-stop use this as the full ring. */
const FLOATING_VOICE_MAX_MS = 120_000;
const COMMAND_HISTORY_STORAGE_KEY = 'vel.web.commandHistory.v1';

function trimIntentToken(token: string): string {
  return token.trim().replace(/^[('"`[{<]+|[)'"`}\].,;:!?]+$/g, '');
}

function looksLikeLocalPathToken(token: string): boolean {
  if (!token || token.includes('://')) {
    return false;
  }
  if (token.startsWith('/') || token.startsWith('./') || token.startsWith('../') || token.startsWith('~/')) {
    return true;
  }
  if (!token.includes('/')) {
    return false;
  }
  return /[A-Za-z]/.test(token);
}

function inferImplicitIntent(text: string): NowDockedInputIntentData | null {
  const tokens = text
    .split(/\s+/)
    .map(trimIntentToken)
    .filter(Boolean);
  const hasUrlOrPath = tokens.some((token) =>
    token.startsWith('http://')
    || token.startsWith('https://')
    || token.startsWith('www.')
    || token.startsWith('file://')
    || looksLikeLocalPathToken(token)
  );
  return hasUrlOrPath ? 'url' : null;
}

type ExplicitCommandParse =
  | {
      mode: 'slash' | 'vel' | 'spoken_slash';
      rawText: string;
      canonicalText: string;
      tokens: string[];
      displayTokens: string[];
    }
  | null;

type VoiceUiState = 'idle' | 'listening' | 'transcribing' | 'recorded' | 'error' | 'unsupported';

function voiceSurfaceForViewport(surface: ViewportSurface): string {
  switch (surface) {
    case 'mobile':
      return 'mobile_web';
    case 'tablet':
      return 'tablet_web';
    case 'desktop':
    default:
      return 'web';
  }
}

function sourceDeviceForViewport(surface: ViewportSurface): string {
  switch (surface) {
    case 'mobile':
      return 'mobile_browser';
    case 'tablet':
      return 'tablet_browser';
    case 'desktop':
    default:
      return 'browser';
  }
}

function canonicalizeCommandTokens(tokens: string[]): string[] {
  if (tokens.length >= 2) {
    const [first, second, ...rest] = tokens;
    if (first === 'check' && second === 'in') {
      return ['checkin', ...rest];
    }
  }
  return tokens.map((token, index) => {
    if (index === 0 && (token === 'check-in' || token === 'check_in')) {
      return 'checkin';
    }
    return token;
  });
}

function formatCanonicalCommand(tokens: string[]): string {
  return tokens.length ? `vel ${tokens.join(' ')}` : 'vel';
}

function parseExplicitCommandInput(text: string): ExplicitCommandParse {
  const trimmed = text.trim();
  if (!trimmed) {
    return null;
  }

  if (trimmed.startsWith('/')) {
    const tokens = trimmed.split(/\s+/).filter(Boolean);
    const [firstToken = ''] = tokens;
    if (firstToken === '/') {
      return {
        mode: 'slash',
        rawText: trimmed,
        canonicalText: 'vel',
        tokens: [],
        displayTokens: [],
      };
    }
    const commandToken = firstToken.slice(1);
    if (!commandToken || commandToken.includes('/')) {
      return null;
    }
    if (!/^[A-Za-z][A-Za-z0-9_-]*$/.test(commandToken)) {
      return null;
    }
    const canonicalTokens = canonicalizeCommandTokens([commandToken, ...tokens.slice(1)]);
    return {
      mode: 'slash',
      rawText: trimmed,
      canonicalText: formatCanonicalCommand(canonicalTokens),
      tokens: canonicalTokens,
      displayTokens: [commandToken, ...tokens.slice(1)],
    };
  }

  if (trimmed === 'slash') {
    return {
      mode: 'spoken_slash',
      rawText: trimmed,
      canonicalText: 'vel',
      tokens: [],
      displayTokens: [],
    };
  }

  if (trimmed.startsWith('slash ')) {
    const tokens = trimmed.split(/\s+/).filter(Boolean).slice(1);
    if (tokens.length === 0) {
      return null;
    }
    const [commandToken] = tokens;
    if (!/^[A-Za-z][A-Za-z0-9_-]*$/.test(commandToken)) {
      return null;
    }
    const canonicalTokens = canonicalizeCommandTokens(tokens);
    return {
      mode: 'spoken_slash',
      rawText: trimmed,
      canonicalText: formatCanonicalCommand(canonicalTokens),
      tokens: canonicalTokens,
      displayTokens: tokens,
    };
  }

  if (trimmed === 'vel') {
    return {
      mode: 'vel',
      rawText: trimmed,
      canonicalText: 'vel',
      tokens: [],
      displayTokens: [],
    };
  }

  if (!trimmed.startsWith('vel ')) {
    return null;
  }

  const tokens = trimmed.split(/\s+/).filter(Boolean);
  if (tokens[0] !== 'vel') {
    return null;
  }
  const displayTokens = tokens.slice(1);
  const canonicalTokens = canonicalizeCommandTokens(displayTokens);
  return {
    mode: 'vel',
    rawText: trimmed,
    canonicalText: formatCanonicalCommand(canonicalTokens),
    tokens: canonicalTokens,
    displayTokens,
  };
}

function inferExplicitCommandIntent(text: string): NowDockedInputIntentData | null {
  return parseExplicitCommandInput(text) ? 'command' : null;
}

function formatVoiceClock(ms: number): string {
  const s = Math.max(0, Math.floor(ms / 1000));
  const m = Math.floor(s / 60);
  const r = s % 60;
  return `${m}:${r.toString().padStart(2, '0')}`;
}

function FloatingMicPieRing({ progress, warn }: { progress: number; warn: boolean }) {
  const p = Math.min(1, Math.max(0, progress));
  const r = 17;
  const c = 2 * Math.PI * r;
  const dashOffset = c * (1 - p);
  const stroke = warn ? 'rgb(248 113 113)' : 'rgb(255 107 0)';
  return (
    <svg
      className="pointer-events-none absolute inset-0 h-full w-full"
      viewBox="0 0 44 44"
      aria-hidden
    >
      <circle
        cx="22"
        cy="22"
        r={r}
        fill="none"
        stroke="rgba(255,255,255,0.1)"
        strokeWidth="3"
      />
      <g transform="rotate(-90 22 22)">
        <circle
          cx="22"
          cy="22"
          r={r}
          fill="none"
          stroke={stroke}
          strokeWidth="3"
          strokeLinecap="round"
          strokeDasharray={c}
          strokeDashoffset={dashOffset}
          className="transition-[stroke-dashoffset] duration-100 ease-linear"
        />
      </g>
    </svg>
  );
}

export interface MessageComposerProps {
  viewContext?: ViewContextEnvelope;
  conversationId?: string | null;
  onOptimisticSend?: (text: string) => string | undefined;
  onBeforeAssistantSubmit?: (
    payload: SubmittedAssistantEntryPayload,
  ) => Promise<MessageComposerSubmitOverrideResult | null> | MessageComposerSubmitOverrideResult | null;
  onSent: (
    clientMessageId: string | undefined,
    response: AssistantEntryResponse,
    submitted: SubmittedAssistantEntryPayload,
  ) => void;
  onSendFailed?: (clientMessageId: string | undefined) => void;
  onVoiceUnavailable?: () => void;
  onOpenMiniMode?: (conversationId: string | null) => void;
  onCommand?: (command: string) => {
    handled: boolean;
    message?: string;
    error?: boolean;
  } | null;
  compact?: boolean;
  compactTui?: boolean;
  hideHelperText?: boolean;
  floating?: boolean;
  surface?: ViewportSurface;
  floatingOffsetClassName?: string;
  keyboardInsetPx?: number;
  submitOnEnter?: boolean;
  disabled?: boolean;
  disabledReason?: string | null;
  onDisabledInteract?: () => void;
}

type AttachmentDraft = {
  id: string;
  name: string;
  kind: 'file' | 'image';
  mimeType: string | null;
  sizeBytes: number | null;
  lastModifiedMs: number | null;
};

export interface SubmittedAssistantEntryPayload {
  text: string;
  conversationId: string | null;
  intent: NowDockedInputIntentData | null;
  voice: AssistantEntryVoiceProvenanceData | null;
  attachments: AssistantEntryAttachmentData[] | null;
}

export interface MessageComposerSubmitOverrideResult {
  handled: boolean;
  error?: string | null;
}

export function MessageComposer({
  viewContext,
  conversationId,
  onOptimisticSend,
  onBeforeAssistantSubmit,
  onSent,
  onSendFailed,
  onVoiceUnavailable,
  onOpenMiniMode,
  onCommand,
  compact = false,
  compactTui = false,
  hideHelperText = false,
  floating = false,
  surface = 'desktop',
  floatingOffsetClassName = 'bottom-5',
  keyboardInsetPx,
  submitOnEnter = true,
  disabled = false,
  disabledReason = null,
  onDisabledInteract,
}: MessageComposerProps) {
  const [text, setText] = useState('');
  const [draftViewContext, setDraftViewContext] = useState<ViewContextEnvelope | null>(null);
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [retryPayload, setRetryPayload] = useState<SubmittedAssistantEntryPayload | null>(null);
  const [commandMessage, setCommandMessage] = useState<string | null>(null);
  const [commandMessageError, setCommandMessageError] = useState(false);
  const [pendingVoice, setPendingVoice] = useState<AssistantEntryVoiceProvenanceData | null>(null);
  const pendingVoiceRef = useRef<AssistantEntryVoiceProvenanceData | null>(null);
  const voicePressActiveRef = useRef(false);
  const voiceLatchedRef = useRef(false);
  /** Counts browser STT `onend` auto-restarts per press/latch (avoids tight loops if start fails). */
  const voiceSttResumeCountRef = useRef(0);
  const voicePrevIsListeningRef = useRef(false);
  const [voiceElapsedMs, setVoiceElapsedMs] = useState(0);
  const [voiceLatched, setVoiceLatched] = useState(false);
  const [detectedKeyboardInsetPx, setDetectedKeyboardInsetPx] = useState(0);
  const [attachmentMenuOpen, setAttachmentMenuOpen] = useState(false);
  const [queuedAttachments, setQueuedAttachments] = useState<AttachmentDraft[]>([]);
  const [selectedIntent, setSelectedIntent] = useState<NowDockedInputIntentData | null>(null);
  const [commandCompletion, setCommandCompletion] = useState<CommandCompleteResponseData | null>(null);
  const [commandCompletionLoading, setCommandCompletionLoading] = useState(false);
  const [commandHistory, setCommandHistory] = useState<string[]>([]);
  const [commandHistoryIndex, setCommandHistoryIndex] = useState<number | null>(null);
  const [completionSelectionIndex, setCompletionSelectionIndex] = useState(0);
  const commandDraftBeforeHistoryRef = useRef('');
  const composingRef = useRef(false);
  const attachmentMenuRef = useRef<HTMLDivElement | null>(null);
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const imageInputRef = useRef<HTMLInputElement | null>(null);
  const textareaRef = useRef<HTMLTextAreaElement | null>(null);
  const activeRequestRef = useRef<{
    canceled: boolean;
    clientMessageId: string | undefined;
    payload: SubmittedAssistantEntryPayload;
  } | null>(null);

  const appendVoiceTranscript = useCallback((transcript: string) => {
    setText((prev) => (prev ? `${prev} ${transcript}` : transcript));
    const voiceDraft = {
      surface: voiceSurfaceForViewport(surface),
      source_device: sourceDeviceForViewport(surface),
      locale: typeof navigator === 'undefined' ? 'en-US' : navigator.language ?? 'en-US',
      transcript_origin: 'local_browser_stt',
      recorded_at: new Date().toISOString(),
    };
    pendingVoiceRef.current = voiceDraft;
    setPendingVoice(voiceDraft);
  }, [surface]);

  const voiceRecognition = useSpeechRecognition({
    onResult: appendVoiceTranscript,
    continuous: true,
  }) ?? {
    isSupported: false,
    isListening: false,
    error: null,
    start: () => undefined,
    stop: () => undefined,
    interimTranscript: '',
  };

  const {
    isSupported: voiceSupported,
    isListening,
    error: voiceError,
    start: startVoice,
    stop: stopVoice,
    interimTranscript,
  } = voiceRecognition;

  useEffect(() => {
    if (
      keyboardInsetPx !== undefined
      || !floating
      || typeof window === 'undefined'
      || !window.visualViewport
    ) {
      setDetectedKeyboardInsetPx(0);
      return;
    }

    const visualViewport = window.visualViewport;
    const updateKeyboardInset = () => {
      const inset = window.innerHeight - visualViewport.height - visualViewport.offsetTop;
      setDetectedKeyboardInsetPx(inset >= 80 ? Math.round(inset) : 0);
    };

    updateKeyboardInset();
    visualViewport.addEventListener('resize', updateKeyboardInset);
    visualViewport.addEventListener('scroll', updateKeyboardInset);
    return () => {
      visualViewport.removeEventListener('resize', updateKeyboardInset);
      visualViewport.removeEventListener('scroll', updateKeyboardInset);
    };
  }, [floating, keyboardInsetPx]);

  useEffect(() => {
    if (typeof window === 'undefined') {
      return;
    }
    try {
      const raw = window.localStorage.getItem(COMMAND_HISTORY_STORAGE_KEY);
      if (!raw) {
        return;
      }
      const parsed = JSON.parse(raw) as unknown;
      if (Array.isArray(parsed)) {
        setCommandHistory(parsed.filter((item): item is string => typeof item === 'string'));
      }
    } catch {
      // ignore malformed local history
    }
  }, []);

  useEffect(() => {
    if (typeof window === 'undefined') {
      return;
    }
    try {
      window.localStorage.setItem(COMMAND_HISTORY_STORAGE_KEY, JSON.stringify(commandHistory.slice(0, 50)));
    } catch {
      // ignore storage failures
    }
  }, [commandHistory]);

  const stopVoiceSession = useCallback(() => {
    voicePressActiveRef.current = false;
    voiceLatchedRef.current = false;
    voiceSttResumeCountRef.current = 0;
    setVoiceLatched(false);
    stopVoice();
  }, [stopVoice]);

  /**
   * Chrome/WebKit often end the STT session (`onend`) while the mic is still held or latched.
   * If the user is still recording, start a new recognition instance.
   * Only runs when `isListening` goes from true → false (not while waiting for first `onstart`).
   */
  useEffect(() => {
    if (isListening) {
      voiceSttResumeCountRef.current = 0;
      voicePrevIsListeningRef.current = true;
      return;
    }
    const sessionJustEnded = voicePrevIsListeningRef.current;
    voicePrevIsListeningRef.current = false;
    if (!sessionJustEnded) return;

    const keep = voicePressActiveRef.current || voiceLatchedRef.current;
    if (!keep) return;
    if (voiceSttResumeCountRef.current >= 40) {
      setError('Voice input stopped unexpectedly. Release the mic and try again.');
      stopVoiceSession();
      return;
    }
    voiceSttResumeCountRef.current += 1;
    const id = window.setTimeout(() => {
      if (!voicePressActiveRef.current && !voiceLatchedRef.current) return;
      startVoice();
    }, 0);
    return () => window.clearTimeout(id);
  }, [isListening, startVoice, stopVoiceSession]);

  /** Elapsed time + auto-stop at max while the recognizer is running. */
  useEffect(() => {
    if (!isListening) {
      setVoiceElapsedMs(0);
      return;
    }
    const started = Date.now();
    setVoiceElapsedMs(0);
    const id = window.setInterval(() => {
      const elapsed = Date.now() - started;
      setVoiceElapsedMs(elapsed);
      if (elapsed >= FLOATING_VOICE_MAX_MS) {
        window.clearInterval(id);
        setError(`Maximum recording length (${formatVoiceClock(FLOATING_VOICE_MAX_MS)}) reached.`);
        stopVoiceSession();
      }
    }, 100);
    return () => window.clearInterval(id);
  }, [isListening, stopVoiceSession]);

  useEffect(() => {
    if (!isListening || !voiceLatched) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        stopVoiceSession();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [isListening, voiceLatched, stopVoiceSession]);

  useEffect(() => {
    if (!attachmentMenuOpen) return;
    const onPointerDown = (event: PointerEvent) => {
      const target = event.target as Node | null;
      if (target && attachmentMenuRef.current?.contains(target)) {
        return;
      }
      setAttachmentMenuOpen(false);
    };
    window.addEventListener('pointerdown', onPointerDown);
    return () => window.removeEventListener('pointerdown', onPointerDown);
  }, [attachmentMenuOpen]);

  /** Text committed in the textarea plus any in-flight STT (not yet appended to `text`). */
  const mergedMessage = useMemo(() => {
    const t = text.trim();
    const i = interimTranscript.trim();
    if (t && i) return `${t} ${i}`;
    return t || i;
  }, [text, interimTranscript]);

  const hasSendablePayload = mergedMessage.trim().length > 0;
  const attachmentPayload = useMemo<AssistantEntryAttachmentData[] | null>(() => {
    const attachments: AssistantEntryAttachmentData[] = queuedAttachments.map((attachment) => ({
      kind: attachment.kind,
      label: attachment.name,
      mime_type: attachment.mimeType,
      metadata: {
        size_bytes: attachment.sizeBytes,
        last_modified_ms: attachment.lastModifiedMs,
      },
    }));
    // The human clicked Add and can see the complete snapshot in the draft.
    // If it was removed/edited, never transmit the hidden structured version.
    if (draftViewContext && text.includes(VIEW_CONTEXT_DRAFT_MARKER + '\n' + JSON.stringify(draftViewContext))) {
      attachments.push(viewContextAttachment(draftViewContext));
    }
    return attachments.length ? attachments : null;
  }, [queuedAttachments, draftViewContext, text]);
  const explicitCommand = useMemo(() => parseExplicitCommandInput(text), [text]);
  const commandCompletionTokens = explicitCommand?.tokens ?? null;

  useEffect(() => {
    setCompletionSelectionIndex(0);
  }, [text]);

  useEffect(() => {
    if (disabled || sending || !commandCompletionTokens) {
      setCommandCompletion(null);
      setCommandCompletionLoading(false);
      return;
    }

    let cancelled = false;
    const timeoutId = window.setTimeout(async () => {
      setCommandCompletionLoading(true);
      try {
        const response = await loadCommandCompletion(text, commandCompletionTokens);
        if (cancelled) {
          return;
        }
        setCommandCompletion(response.ok ? (response.data ?? null) : null);
      } catch {
        if (!cancelled) {
          setCommandCompletion(null);
        }
      } finally {
        if (!cancelled) {
          setCommandCompletionLoading(false);
        }
      }
    }, 120);

    return () => {
      cancelled = true;
      window.clearTimeout(timeoutId);
    };
  }, [commandCompletionTokens, disabled, sending, text]);

  const send = useCallback(async () => {
    const trimmed = mergedMessage.trim();
    if (!trimmed || sending) return;
    const normalizedCommand = parseExplicitCommandInput(trimmed);
    const sendText = normalizedCommand?.canonicalText ?? trimmed;
    const explicitCommandIntent = normalizedCommand ? 'command' : inferExplicitCommandIntent(trimmed);
    if (trimmed.startsWith('/') && onCommand) {
      const commandResult = onCommand(trimmed);
      if (!commandResult && !explicitCommandIntent) {
        setCommandMessage('Unknown command. Type /help for available commands.');
        setCommandMessageError(true);
        return;
      }
      if (commandResult?.message) {
        setCommandMessage(commandResult.message);
        setCommandMessageError(Boolean(commandResult.error));
      } else {
        setCommandMessage(null);
        setCommandMessageError(false);
      }
      if (commandResult?.handled) {
        setError(null);
        setText('');
        setQueuedAttachments([]);
        setSelectedIntent(null);
        pendingVoiceRef.current = null;
        setPendingVoice(null);
        return;
      }
      if (!explicitCommandIntent && commandResult?.error) {
        setError(commandResult.message ?? 'Unknown command. Type /help for available commands.');
        return;
      }
      if (!explicitCommandIntent && !commandResult?.message) {
        setError('Unknown command. Type /help for available commands.');
        return;
      }
    }
    if (disabled) {
      setError(disabledReason ?? 'Cannot send message right now.');
      return;
    }
    if (!conversationId && onCommand) {
      setError(disabledReason ?? 'Select a thread before sending.');
      return;
    }
    setError(null);
    setRetryPayload(null);
    setCommandMessage(null);
    setCommandMessageError(false);
    setSending(true);
    const intent = explicitCommandIntent ?? selectedIntent ?? inferImplicitIntent(sendText);
    const submittedPayload: SubmittedAssistantEntryPayload = {
      text: sendText,
      conversationId: conversationId ?? null,
      intent,
      voice: pendingVoiceRef.current,
      attachments: attachmentPayload,
    };
    let overrideResult: MessageComposerSubmitOverrideResult | null | undefined;
    try {
      overrideResult = await onBeforeAssistantSubmit?.(submittedPayload);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Send failed');
      setRetryPayload(submittedPayload);
      setSending(false);
      return;
    }
    if (overrideResult?.handled) {
      if (overrideResult.error) {
        setError(overrideResult.error);
        setRetryPayload(submittedPayload);
      } else {
        setText('');
        setQueuedAttachments([]);
        setSelectedIntent(null);
        pendingVoiceRef.current = null;
        setPendingVoice(null);
      }
      setSending(false);
      return;
    }
    const clientMessageId = onOptimisticSend?.(sendText);
    const activeRequest = {
      canceled: false,
      clientMessageId,
      payload: submittedPayload,
    };
    activeRequestRef.current = activeRequest;
    try {
      const res = await submitAssistantEntry(
        sendText,
        conversationId,
        pendingVoiceRef.current,
        intent,
        attachmentPayload,
      );
      if (activeRequest.canceled || activeRequestRef.current !== activeRequest) {
        return;
      }
      if (res.ok && res.data) {
        onSent(clientMessageId, res.data, submittedPayload);
        if (normalizedCommand?.canonicalText) {
          setCommandHistory((current) => {
            const next = [
              normalizedCommand.canonicalText,
              ...current.filter((item) => item !== normalizedCommand.canonicalText),
            ];
            return next.slice(0, 50);
          });
          setCommandHistoryIndex(null);
        }
        setText('');
        setQueuedAttachments([]);
        setSelectedIntent(null);
        pendingVoiceRef.current = null;
        setPendingVoice(null);
        if (res.data.assistant_error) {
          const readiness = res.data.chat_readiness?.summary;
          setError(readiness ? `${res.data.assistant_error} ${readiness}` : res.data.assistant_error);
          setRetryPayload(res.data.assistant_error_retryable ? submittedPayload : null);
        }
      } else if (res.ok && !res.data) {
        onSendFailed?.(clientMessageId);
        setError("Server didn't return the message. Try again.");
        setRetryPayload(submittedPayload);
      } else {
        onSendFailed?.(clientMessageId);
        setError(res.error?.message ?? 'Send failed');
        setRetryPayload(submittedPayload);
      }
    } catch (err) {
      if (activeRequest.canceled || activeRequestRef.current !== activeRequest) {
        return;
      }
      onSendFailed?.(clientMessageId);
      setError(err instanceof Error ? err.message : 'Send failed');
      setRetryPayload(submittedPayload);
    } finally {
      if (activeRequestRef.current === activeRequest) {
        activeRequestRef.current = null;
        setSending(false);
      }
    }
  }, [
    mergedMessage,
    conversationId,
    sending,
    attachmentPayload,
    onOptimisticSend,
    onBeforeAssistantSubmit,
    onSent,
    onSendFailed,
    disabled,
    disabledReason,
    onCommand,
    selectedIntent,
  ]);

  const cancelActiveTurn = useCallback(() => {
    const activeRequest = activeRequestRef.current;
    if (!activeRequest) return;
    activeRequest.canceled = true;
    activeRequestRef.current = null;
    onSendFailed?.(activeRequest.clientMessageId);
    setRetryPayload(activeRequest.payload);
    setSending(false);
    setError('Assistant turn canceled. Late response ignored.');
  }, [onSendFailed]);

  const retryLastFailure = useCallback(() => {
    if (!retryPayload || sending) return;
    setText(retryPayload.text);
    setSelectedIntent(retryPayload.intent);
    pendingVoiceRef.current = retryPayload.voice;
    setPendingVoice(retryPayload.voice);
    setQueuedAttachments([]);
    setRetryPayload(null);
    setError('Retry loaded. Press Send to rerun the assistant turn.');
    window.setTimeout(() => {
      textareaRef.current?.focus();
    }, 0);
  }, [retryPayload, sending]);

  const enqueueAttachments = useCallback((files: FileList | null, kind: AttachmentDraft['kind']) => {
    if (!files || files.length === 0) return;
    const next = Array.from(files).map((file, index) => ({
      id: `${kind}_${file.name}_${file.lastModified}_${index}`,
      name: file.name,
      kind,
      mimeType: file.type || null,
      sizeBytes: Number.isFinite(file.size) ? file.size : null,
      lastModifiedMs: Number.isFinite(file.lastModified) ? file.lastModified : null,
    }));
    setQueuedAttachments((current) => [...current, ...next]);
    setAttachmentMenuOpen(false);
  }, []);

  const removeQueuedAttachment = useCallback((id: string) => {
    setQueuedAttachments((current) => current.filter((attachment) => attachment.id !== id));
  }, []);

  const selectIntent = useCallback((intent: NowDockedInputIntentData) => {
    setSelectedIntent(intent);
    setAttachmentMenuOpen(false);
    window.setTimeout(() => {
      textareaRef.current?.focus();
    }, 0);
  }, []);

  const applyCommandHint = useCallback((hint: string) => {
    setText((current) => {
      const parsed = parseExplicitCommandInput(current);
      if (!parsed) {
        return `vel ${hint}`;
      }
      const nextTokens = [...parsed.tokens, hint];
      return formatCanonicalCommand(nextTokens);
    });
    setCommandHistoryIndex(null);
    window.setTimeout(() => {
      textareaRef.current?.focus();
    }, 0);
  }, []);

  const completionHints = useMemo(
    () => commandCompletion?.completion_hints ?? [],
    [commandCompletion?.completion_hints],
  );
  const commandHintSuggestions = commandCompletion?.intent_hints?.suggestions ?? [];
  const selectedCompletionHint = completionHints[Math.min(completionSelectionIndex, Math.max(0, completionHints.length - 1))] ?? null;
  const commandModeLabel =
    explicitCommand?.mode === 'vel'
      ? 'vel command'
      : explicitCommand?.mode === 'slash'
        ? 'slash alias'
        : explicitCommand?.mode === 'spoken_slash'
          ? 'spoken alias'
          : null;
  const showCommandHints = Boolean(
    explicitCommand
      && (
        completionHints.length
        || commandHintSuggestions.length
        || commandCompletionLoading
        || (commandCompletion?.parse_error && (commandCompletionTokens?.length ?? 0) > 0)
      ),
  );
  const commandGhostText = explicitCommand && selectedCompletionHint
    ? ` ${selectedCompletionHint}`
    : '';

  const cycleCommandHistory = useCallback((step: -1 | 1) => {
    if (commandHistory.length === 0) {
      return;
    }
    setCommandHistoryIndex((current) => {
      if (current === null) {
        commandDraftBeforeHistoryRef.current = text;
      }
      const nextIndex = current === null
        ? (step < 0 ? 0 : commandHistory.length - 1)
        : Math.min(commandHistory.length - 1, Math.max(0, current + (step < 0 ? 1 : -1)));
      const nextValue = commandHistory[nextIndex];
      if (nextValue) {
        setText(nextValue);
      }
      return nextIndex;
    });
  }, [commandHistory, text]);

  const acceptSelectedCompletion = useCallback(() => {
    if (!completionHints.length) {
      return false;
    }
    applyCommandHint(completionHints[Math.min(completionSelectionIndex, completionHints.length - 1)]!);
    return true;
  }, [applyCommandHint, completionHints, completionSelectionIndex]);

  const handleKeyDown = (e: React.KeyboardEvent) => {
    const nativeEvent = e.nativeEvent as KeyboardEvent & { isComposing?: boolean };
    const textarea = textareaRef.current;
    const selectionAtEnd = Boolean(
      textarea
        && textarea.selectionStart === textarea.value.length
        && textarea.selectionEnd === textarea.value.length,
    );
    if (e.key === 'Tab' && explicitCommand && completionHints.length > 0) {
      e.preventDefault();
      if (completionHints.length === 1) {
        acceptSelectedCompletion();
      } else {
        setCompletionSelectionIndex((current) => (current + 1) % completionHints.length);
      }
      return;
    }
    if (
      e.key === 'ArrowRight'
      && completionHints.length > 0
      && selectionAtEnd
    ) {
      e.preventDefault();
      acceptSelectedCompletion();
      return;
    }
    if (e.key === 'ArrowUp' && (explicitCommand || text.trim().length === 0)) {
      e.preventDefault();
      cycleCommandHistory(-1);
      return;
    }
    if (e.key === 'ArrowDown' && commandHistoryIndex !== null) {
      e.preventDefault();
      if (commandHistoryIndex <= 0) {
        setCommandHistoryIndex(null);
        setText(commandDraftBeforeHistoryRef.current);
      } else {
        cycleCommandHistory(1);
      }
      return;
    }
    if (e.key === 'Escape' && (showCommandHints || commandHistoryIndex !== null)) {
      e.preventDefault();
      setCommandHistoryIndex(null);
      setCompletionSelectionIndex(0);
      return;
    }
    if (e.key === 'Enter' && !e.shiftKey && submitOnEnter) {
      if (composingRef.current || nativeEvent.isComposing || nativeEvent.keyCode === 229) {
        return;
      }
      e.preventDefault();
      void send();
    }
  };

  const beginVoiceCapture = (): boolean => {
    if (sending || disabled || !voiceSupported || voicePressActiveRef.current) {
      return false;
    }
    if (voiceError) setError(null);
    voicePressActiveRef.current = true;
    startVoice();
    return true;
  };

  const endVoiceCapture = () => {
    if (voiceLatchedRef.current) {
      return;
    }
    if (!voicePressActiveRef.current) {
      return;
    }
    voicePressActiveRef.current = false;
    stopVoice();
  };

  const handleMicDoubleClick = (e: React.MouseEvent<HTMLButtonElement>) => {
    e.preventDefault();
    e.stopPropagation();
    if (sending || disabled) return;
    if (!voiceSupported) {
      onVoiceUnavailable?.();
      return;
    }
    if (voiceError) setError(null);
    if (voiceLatchedRef.current) {
      stopVoiceSession();
      return;
    }
    if (isListening && !voiceLatchedRef.current) {
      voiceLatchedRef.current = true;
      setVoiceLatched(true);
      return;
    }
    voiceLatchedRef.current = true;
    setVoiceLatched(true);
    beginVoiceCapture();
  };

  const handleMicPointerDown = (e: React.PointerEvent<HTMLButtonElement>) => {
    if (e.pointerType === 'mouse' && e.button !== 0) return;
    if (sending || disabled) return;
    if (!voiceSupported) {
      onVoiceUnavailable?.();
      return;
    }
    if (voiceError) setError(null);
    if (voiceLatchedRef.current) {
      stopVoiceSession();
      return;
    }
    if (!beginVoiceCapture()) return;
    try {
      e.currentTarget.setPointerCapture(e.pointerId);
    } catch {
      /* setPointerCapture unsupported or already captured */
    }
  };

  const handleMicPointerUp = (e: React.PointerEvent<HTMLButtonElement>) => {
    try {
      if (typeof e.currentTarget.hasPointerCapture === 'function' && e.currentTarget.hasPointerCapture(e.pointerId)) {
        e.currentTarget.releasePointerCapture(e.pointerId);
      }
    } catch {
      /* ignore */
    }
    endVoiceCapture();
  };

  const handleMicKeyboardDown = () => {
    if (sending || disabled) return;
    if (!voiceSupported) {
      onVoiceUnavailable?.();
      return;
    }
    if (voiceError) setError(null);
    if (voiceLatchedRef.current) {
      stopVoiceSession();
      return;
    }
    beginVoiceCapture();
  };

  const handleVoiceKeyDown = (e: React.KeyboardEvent<HTMLButtonElement>) => {
    if (e.repeat) {
      return;
    }
    if (e.key === ' ' || e.key === 'Enter') {
      e.preventDefault();
      handleMicKeyboardDown();
    }
  };

  const handleVoiceKeyUp = (e: React.KeyboardEvent<HTMLButtonElement>) => {
    if (voiceLatchedRef.current) {
      return;
    }
    if (e.key === ' ' || e.key === 'Enter') {
      e.preventDefault();
      endVoiceCapture();
    }
  };

  const showSendButton = compactTui ? false : !floating || sending || hasSendablePayload;
  const interactionDisabled = sending || disabled;

  const voiceHint = voiceSupported
    ? voiceError
      ? 'Voice input is unavailable right now. Type your message or try the mic again.'
      : isListening
      ? voiceLatched
        ? 'Hands-free recording — tap the mic or press Esc to stop. Transcript stays local until you send.'
        : 'Release to stop. Transcript stays local until you send it.'
      : floating
        ? `Hold the mic to talk, or double-click for hands-free (up to ${formatVoiceClock(FLOATING_VOICE_MAX_MS)}). Vel routes the transcript into Now, Inbox, or Threads.`
        : 'Hold the mic to talk locally. Vel routes the transcript into Now, Inbox, or Threads.'
    : 'Local speech-to-text is not available in this browser yet. Type your message instead.';

  const micAriaLabel = isListening
    ? voiceLatched
      ? 'Hands-free recording — tap to stop'
      : 'Release to stop local voice input'
    : floating
      ? 'Hold to talk locally; double-click for hands-free recording'
      : 'Hold to talk locally';

  const micTitle = isListening
    ? voiceLatched
      ? 'Hands-free — tap mic or Esc to stop'
      : 'Release to stop local voice input'
    : floating
      ? `Hold for push-to-talk, or double-click for hands-free (max ${formatVoiceClock(FLOATING_VOICE_MAX_MS)})`
      : 'Hold to talk locally with browser speech-to-text';

  const voiceProgress = voiceElapsedMs / FLOATING_VOICE_MAX_MS;
  const voiceUiState: VoiceUiState = !voiceSupported
    ? 'unsupported'
    : voiceError
      ? 'error'
      : isListening && interimTranscript
        ? 'transcribing'
        : isListening
          ? 'listening'
          : pendingVoice
            ? 'recorded'
            : 'idle';
  const voiceStatusLabel = voiceUiState === 'error'
    ? 'Voice error'
    : voiceUiState === 'transcribing'
      ? 'Transcribing'
      : voiceUiState === 'listening'
        ? voiceLatched ? 'Recording' : 'Listening'
        : voiceUiState === 'recorded'
          ? 'Recorded'
          : null;
  const compactTuiAgentStatus = sending
    ? 'Agent thinking'
    : isListening
      ? 'Agent listening'
      : pendingVoice
        ? 'Voice draft captured'
        : interactionDisabled
          ? 'Agent offline'
          : 'Agent live';

  const micButtonEl = floating ? (
      <div className={`flex items-center ${isListening ? 'gap-1' : ''}`}>
        {isListening ? (
          <span
            className="font-mono text-[10px] leading-none tabular-nums text-zinc-400"
            aria-live="polite"
            aria-label={`Recording ${formatVoiceClock(voiceElapsedMs)} of ${formatVoiceClock(FLOATING_VOICE_MAX_MS)}`}
          >
            {formatVoiceClock(voiceElapsedMs)}
          </span>
        ) : null}
        <button
          type="button"
          onPointerDown={handleMicPointerDown}
          onPointerUp={handleMicPointerUp}
          onPointerCancel={handleMicPointerUp}
          onDoubleClick={handleMicDoubleClick}
          onKeyDown={handleVoiceKeyDown}
          onKeyUp={handleVoiceKeyUp}
          disabled={interactionDisabled}
          aria-pressed={voiceSupported ? isListening : undefined}
          aria-label={micAriaLabel}
          title={micTitle}
          data-vel-voice-trigger={floating ? 'true' : undefined}
          className={cn(
            'relative flex h-9 w-9 shrink-0 items-center justify-center rounded-full border transition-colors focus:outline-none focus-visible:ring-2 focus-visible:ring-[#ff6b00]/45 disabled:pointer-events-none disabled:opacity-50',
            isListening
              ? 'border-red-700/60 bg-red-950/60 text-red-300'
              : voiceSupported
                ? 'border-transparent text-zinc-500 hover:text-zinc-300'
                : 'border-zinc-800/85 bg-zinc-900/60 text-zinc-500 hover:border-zinc-700 hover:text-zinc-300',
          )}
        >
          {isListening ? (
            <FloatingMicPieRing progress={voiceProgress} warn={voiceProgress >= 0.85} />
          ) : null}
          <span className="relative z-10 flex items-center justify-center">
            <MicIcon listening={isListening} size={14} />
          </span>
        </button>
      </div>
    ) : (
      <button
        type="button"
        onPointerDown={handleMicPointerDown}
        onPointerUp={handleMicPointerUp}
        onPointerCancel={handleMicPointerUp}
        onDoubleClick={handleMicDoubleClick}
        onKeyDown={handleVoiceKeyDown}
        onKeyUp={handleVoiceKeyUp}
        disabled={interactionDisabled}
        aria-pressed={isListening}
        aria-label={micAriaLabel}
        title={micTitle}
        className={cn(
          compactTui
            ? 'absolute right-1 top-1/2 flex h-5 w-5 -translate-y-1/2 items-center justify-center rounded-none border-0 bg-transparent p-0 text-[9px] leading-none text-zinc-500 transition-colors focus:outline-none focus:ring-2 focus:ring-[#ff6b00]/35 disabled:pointer-events-none disabled:opacity-50'
            : `shrink-0 rounded-full border px-3 py-2 text-xs uppercase tracking-[0.18em] transition-colors focus:outline-none focus:ring-2 focus:ring-[#ff6b00]/35 disabled:pointer-events-none disabled:opacity-50 ${
          isListening
            ? 'bg-red-900/40 border-red-600/60 text-red-200'
            : voiceSupported
              ? 'bg-zinc-800/50 border-zinc-700 text-zinc-300 hover:bg-zinc-700/50 hover:text-zinc-100'
              : 'bg-zinc-900/55 border-zinc-800 text-zinc-500 hover:border-zinc-700 hover:text-zinc-300'
            }`,
        )}
      >
        <MicIcon listening={isListening} size={compactTui ? 10 : undefined} />
      </button>
    );

  const sendButtonEl = showSendButton ? (
    <button
      type="button"
      onClick={send}
      disabled={interactionDisabled || !mergedMessage.trim()}
      aria-label="Send"
      className={
        floating
          ? 'flex h-9 w-9 shrink-0 items-center justify-center rounded-full p-0 text-zinc-950 transition hover:brightness-110 focus:outline-none focus-visible:ring-2 focus-visible:ring-[#ff6b00]/45 disabled:pointer-events-none disabled:opacity-40'
          : compactTui
            ? `shrink-0 rounded border border-[#ff6b00]/55 bg-[#ff6b00]/85 px-2 py-1 text-[9px] font-medium text-zinc-950 hover:bg-[#ff8f40] disabled:pointer-events-none disabled:opacity-50 ${mergedMessage.trim() ? 'opacity-100' : 'opacity-0'}`
            : `shrink-0 rounded-full bg-[#ff6b00] px-3 py-2 text-sm font-medium text-zinc-950 hover:bg-[#ff8f40] disabled:pointer-events-none disabled:opacity-50 ${
              mergedMessage.trim() ? 'opacity-100' : 'opacity-0'
            }`
      }
      style={floating ? { backgroundColor: uiTheme.brandHex } : undefined}
    >
      {sending ? (
        <span className={cn('leading-none', compactTui ? 'text-[9px]' : 'text-xs')} aria-hidden>
          …
        </span>
      ) : (
        <SendArrowIcon
          size={floating ? 14 : compactTui ? 12 : 16}
          strokeWidth={2.2}
          className={floating ? 'text-white' : undefined}
        />
      )}
    </button>
  ) : null;

  const attachmentButtonEl = floating ? (
    <div ref={attachmentMenuRef} className="relative flex shrink-0 items-center">
      <button
        type="button"
        aria-label="Add attachment"
        aria-haspopup="menu"
        aria-expanded={attachmentMenuOpen}
        onClick={() => {
          if (disabled) {
            return;
          }
          setAttachmentMenuOpen((open) => !open);
        }}
        disabled={disabled}
        className="relative flex h-9 w-9 shrink-0 items-center justify-center rounded-full border border-transparent text-zinc-500 transition-colors hover:text-zinc-300"
      >
        <PlusIcon size={15} className="block" />
      </button>
      <input
        ref={fileInputRef}
        type="file"
        id="composer-file-upload"
        name="composer-file-upload"
        className="hidden"
        multiple
        onChange={(event) => {
          enqueueAttachments(event.target.files, 'file');
          event.currentTarget.value = '';
        }}
      />
      <input
        ref={imageInputRef}
        type="file"
        id="composer-image-upload"
        name="composer-image-upload"
        className="hidden"
        multiple
        accept="image/*"
        onChange={(event) => {
          enqueueAttachments(event.target.files, 'image');
          event.currentTarget.value = '';
        }}
      />
      {attachmentMenuOpen ? (
        <div
          role="menu"
          aria-label="Attachment types"
          className="absolute bottom-full left-0 z-20 mb-2 min-w-[8rem] rounded-lg border border-[var(--vel-color-border)] bg-[color:var(--vel-color-panel)]/95 p-0.5 shadow-[0_16px_50px_rgba(0,0,0,0.45)] backdrop-blur"
        >
          <button
            type="button"
            role="menuitem"
            onClick={() => selectIntent('task')}
            className="flex w-full items-center gap-1.5 rounded-md px-2 py-0.5 text-left text-[8px] leading-none uppercase tracking-[0.12em] text-[var(--vel-color-text)] whitespace-nowrap transition hover:bg-white/5"
          >
            <ClipboardCheckIcon size={13} />
            <span>Task</span>
          </button>
          <button
            type="button"
            role="menuitem"
            onClick={() => selectIntent('reflection')}
            className="flex w-full items-center gap-1.5 rounded-md px-2 py-0.5 text-left text-[8px] leading-none uppercase tracking-[0.12em] text-[var(--vel-color-text)] whitespace-nowrap transition hover:bg-white/5"
          >
            <SyncIcon size={13} />
            <span>Check-in</span>
          </button>
          <button
            type="button"
            role="menuitem"
            onClick={() => fileInputRef.current?.click()}
            className="flex w-full items-center gap-1.5 rounded-md px-2 py-0.5 text-left text-[8px] leading-none uppercase tracking-[0.12em] text-[var(--vel-color-text)] whitespace-nowrap transition hover:bg-white/5"
          >
            <FileIcon size={13} />
            <span>File</span>
          </button>
          <button
            type="button"
            role="menuitem"
            onClick={() => imageInputRef.current?.click()}
            className="flex w-full items-center gap-1.5 rounded-md px-2 py-0.5 text-left text-[8px] leading-none uppercase tracking-[0.12em] text-[var(--vel-color-text)] whitespace-nowrap transition hover:bg-white/5"
          >
            <ImageIcon size={13} />
            <span>Image</span>
          </button>
        </div>
      ) : null}
    </div>
  ) : null;

  const miniModeButtonEl = floating ? (
    <button
      type="button"
      aria-label="Open mini composer terminal"
      onClick={() => onOpenMiniMode?.(conversationId ?? null)}
      disabled={disabled || interactionDisabled}
      className="flex h-9 w-9 shrink-0 items-center justify-center rounded-full border border-transparent font-['JetBrainsMono_Nerd_Font',_'JetBrains_Mono',_monospace] text-[10px] leading-none -tracking-[0.03em] text-zinc-500 transition-colors hover:text-zinc-300 disabled:pointer-events-none disabled:opacity-50"
    >
      ~/.
    </button>
  ) : null;

  const effectiveKeyboardInsetPx = Math.max(0, Math.round(keyboardInsetPx ?? detectedKeyboardInsetPx));
  const isMobileSurface = surface === 'mobile';

  const containerClass = floating
    ? cn(
      'fixed inset-x-0 z-30 transition-transform duration-150',
      isMobileSurface ? 'px-3' : 'px-4',
      floatingOffsetClassName,
    )
    : compactTui
      ? 'shrink-0 w-full border-t border-[var(--vel-color-border)]/50 bg-[color:var(--vel-color-bg)] px-0 py-1 font-mono'
      : compact
      ? 'shrink-0 border-t border-zinc-800 px-1.5 py-1.5'
      : 'shrink-0 border-t border-zinc-800 p-3';

  const compactFieldClass = compact
    ? compactTui
      ? 'w-full resize-none rounded-none border-0 bg-[color:var(--vel-color-bg)] px-2 py-1 leading-5 text-[10px] font-mono text-[var(--vel-color-text)] placeholder-[var(--vel-color-muted)] transition-colors duration-150 focus:bg-[color:var(--vel-color-panel)]/85 focus:outline-none'
      : 'w-full resize-none rounded-full border-0 bg-zinc-800/30 px-3 py-1 leading-4 text-[11px] placeholder-zinc-500 transition-colors duration-150 focus:bg-zinc-700/55 focus:outline-none'
    : 'w-full resize-none rounded-full border-0 bg-zinc-800/30 px-4 py-2 text-zinc-100 placeholder-zinc-500 transition-colors duration-150 focus:bg-zinc-700/55 focus:outline-none';

  const commandHintPanel = showCommandHints ? (
    <div
      className={cn(
        'mt-1.5 rounded-2xl border border-[var(--vel-color-border)]/70 bg-[color:var(--vel-color-panel)]/88 px-3 py-2 text-[11px] text-[var(--vel-color-text)] backdrop-blur',
        compactTui ? 'mx-0.5' : null,
      )}
      aria-live="polite"
    >
      <div className="flex items-center gap-2 text-[10px] uppercase tracking-[0.14em] text-[var(--vel-color-muted)]">
        <span>{commandModeLabel ?? 'command'}</span>
        {commandCompletionLoading ? <span>Loading…</span> : null}
        {commandCompletion?.parsed ? (
          <span>
            {commandCompletion.parsed.family} {commandCompletion.parsed.verb}
          </span>
        ) : null}
        {commandCompletion?.intent_hints ? (
          <span>{commandCompletion.intent_hints.target_kind}</span>
        ) : null}
        {explicitCommand && explicitCommand.rawText !== explicitCommand.canonicalText ? (
          <span>{explicitCommand.canonicalText}</span>
        ) : null}
      </div>
      {completionHints.length ? (
        <div className="mt-2 flex flex-wrap gap-1.5">
          {completionHints.map((hint, index) => (
            <button
              key={hint}
              type="button"
              onClick={() => applyCommandHint(hint)}
              className={cn(
                'rounded-full border px-2 py-1 text-[10px] uppercase tracking-[0.1em] transition hover:bg-white/5',
                index === completionSelectionIndex
                  ? 'border-[var(--vel-color-accent-border)] bg-white/8 text-[var(--vel-color-text)]'
                  : 'border-[var(--vel-color-border)] text-[var(--vel-color-text)]',
              )}
            >
              {hint}
            </button>
          ))}
        </div>
      ) : null}
      {selectedCompletionHint ? (
        <p className="mt-2 text-[11px] leading-5 text-[var(--vel-color-muted)]">
          `Tab` cycles, `Right Arrow` accepts, `Up/Down` recalls command history.
        </p>
      ) : null}
      {commandHintSuggestions.length ? (
        <p className="mt-2 text-[11px] leading-5 text-[var(--vel-color-muted)]">
          Intent hints: {commandHintSuggestions.join(', ')}
        </p>
      ) : null}
      {!commandCompletionLoading && !completionHints.length && commandCompletion?.parse_error ? (
        <p className="mt-2 text-[11px] leading-5 text-[var(--vel-color-muted)]">
          {commandCompletion.parse_error}
        </p>
      ) : null}
    </div>
  ) : null;

  const containerStyle = floating
    ? ({
      '--vel-keyboard-inset': `${effectiveKeyboardInsetPx}px`,
      transform: effectiveKeyboardInsetPx > 0 ? 'translateY(calc(-1 * var(--vel-keyboard-inset)))' : undefined,
    } as CSSProperties)
    : undefined;

  return (
      <div
        className={containerClass}
        data-surface={surface}
        data-keyboard-open={floating ? effectiveKeyboardInsetPx > 0 : undefined}
        style={containerStyle}
      >
      {viewContext ? (
        <div className="mx-auto mb-1 flex max-w-2xl items-center justify-start">
          <button
            type="button"
            disabled={disabled || sending || text.includes(VIEW_CONTEXT_DRAFT_MARKER) || Boolean(parseExplicitCommandInput(text))}
            className="rounded-full border border-[var(--vel-color-border)] px-2 py-1 text-[11px] text-[var(--vel-color-muted)] disabled:opacity-50"
            onClick={() => {
              setText((current) => contextualDraft(current, viewContext));
              setDraftViewContext(viewContext);
              setSelectedIntent('question');
              textareaRef.current?.focus();
            }}
          >
            Add view context to draft
          </button>
        </div>
      ) : null}
      {(error ?? commandMessage) && (
        <div className="mx-auto mb-1.5 flex max-w-2xl flex-wrap items-center gap-2 text-xs" role="alert">
          <p
            className={cn(
              error || commandMessageError ? 'text-red-400' : 'text-[var(--vel-color-muted)]',
            )}
          >
            {error ?? commandMessage}
          </p>
          {retryPayload ? (
            <button
              type="button"
              onClick={retryLastFailure}
              disabled={sending}
              className="inline-flex items-center gap-1 rounded-full border border-[var(--vel-color-border)] px-2 py-1 text-[11px] text-[var(--vel-color-text)] disabled:opacity-50"
            >
              <SyncIcon size={12} />
              Retry
            </button>
          ) : null}
        </div>
      )}
      <div className={cn('relative mx-auto flex gap-2', compactTui ? 'w-full max-w-none items-center' : 'max-w-2xl items-end', floating ? 'group w-full items-center' : null, floating && isMobileSurface ? 'max-w-none' : null)}>
        {sending ? (
          <button
            type="button"
            aria-label="Cancel assistant turn"
            onClick={cancelActiveTurn}
            className="absolute -top-9 right-0 z-20 inline-flex items-center gap-1 rounded-full border border-[var(--vel-color-border)] bg-[var(--vel-color-panel)] px-2 py-1 text-[11px] text-[var(--vel-color-muted)]"
          >
            <CloseIcon size={12} />
            Cancel
          </button>
        ) : null}
        {disabled ? (
            <button
              type="button"
              aria-label={disabledReason ?? 'Composer disabled'}
          className={cn(
            'absolute inset-0 z-20 cursor-not-allowed',
            floating ? null : compactTui ? 'rounded-none' : 'rounded-[1.75rem]',
        )}
            onClick={() => onDisabledInteract?.()}
          />
        ) : null}
        {floating ? (
          <div className="min-w-0 w-full flex-1">
          <div className={cn('vel-composer-gradient-border min-w-0 w-full rounded-full p-px transition-[opacity,filter] duration-150', disabled ? 'opacity-45 saturate-0 grayscale' : null)}>
          <div className={cn('flex items-center gap-2 rounded-full bg-zinc-950/95 py-2 pl-2 pr-2 backdrop-blur transition-[opacity,filter] duration-150', isMobileSurface ? 'min-h-14' : null, disabled ? 'opacity-80 saturate-0 grayscale' : null)}>
            {attachmentButtonEl}
            {queuedAttachments.length ? (
              <div className="flex max-w-[14rem] shrink-0 items-center gap-1 overflow-x-auto py-0.5">
                {queuedAttachments.map((attachment) => (
                  <span
                    key={attachment.id}
                    className="inline-flex shrink-0 items-center gap-1 rounded-full border border-[var(--vel-color-border)] bg-white/5 px-2 py-1 text-[10px] uppercase tracking-[0.12em] text-[var(--vel-color-muted)]"
                  >
                    {attachment.kind === 'image' ? <ImageIcon size={10} /> : <FileIcon size={10} />}
                    <span className="max-w-[6rem] truncate">{attachment.name}</span>
                    <button
                      type="button"
                      aria-label={`Remove ${attachment.name}`}
                      onClick={() => removeQueuedAttachment(attachment.id)}
                    className="inline-flex h-3.5 w-3.5 items-center justify-center rounded-full text-current/80 transition hover:bg-white/10 hover:text-[var(--vel-color-text)]"
                    >
                      <CloseIcon size={10} />
                    </button>
                  </span>
                ))}
              </div>
            ) : null}
            {selectedIntent ? (
              <span
                className="inline-flex shrink-0 items-center gap-1 rounded-full border border-[var(--vel-color-accent-border)] bg-[color:var(--vel-color-panel)]/88 px-2 py-1 text-[10px] font-medium uppercase tracking-[0.14em] text-[var(--vel-color-accent-soft)]"
              >
                <ClipboardCheckIcon size={10} />
                <span>{selectedIntent === 'reflection' ? 'check-in' : selectedIntent}</span>
                <button
                  type="button"
                  aria-label={`Clear ${selectedIntent === 'reflection' ? 'check-in' : selectedIntent} intent`}
                  onClick={() => setSelectedIntent(null)}
                  className="inline-flex h-3.5 w-3.5 items-center justify-center rounded-full text-current/80 transition hover:bg-white/10 hover:text-[var(--vel-color-text)]"
                >
                  <CloseIcon size={10} />
                </button>
              </span>
            ) : null}
            {commandModeLabel ? (
              <span className="inline-flex shrink-0 items-center rounded-full border border-[var(--vel-color-border)] bg-white/5 px-2 py-1 font-['JetBrainsMono_Nerd_Font',_'JetBrains_Mono',_monospace] text-[10px] font-medium uppercase tracking-[0.08em] text-[var(--vel-color-muted)]">
                {explicitCommand?.canonicalText === 'vel' ? 'vel>' : 'vel>'}
              </span>
            ) : null}
            <div className="relative min-w-0 flex-1">
              {explicitCommand && commandGhostText ? (
                <div
                  aria-hidden
                  className="pointer-events-none absolute inset-y-0 left-0 right-0 overflow-hidden py-0 text-[13px] leading-6"
                >
                  <span className="invisible whitespace-pre-wrap">{text}</span>
                  <span className="whitespace-pre-wrap text-[var(--vel-color-muted)]/45">{commandGhostText}</span>
                </div>
              ) : null}
              <textarea
                ref={textareaRef}
                id="floating-message-composer-input"
                name="floating-message-composer-input"
                aria-label="Message composer"
                value={text}
                onChange={(e) => {
                  setText(e.target.value);
                  setCommandHistoryIndex(null);
                  setCommandMessage(null);
                  setCommandMessageError(false);
                  setError(null);
                }}
                onCompositionStart={() => {
                  composingRef.current = true;
                }}
                onCompositionEnd={() => {
                  composingRef.current = false;
                }}
                onKeyDown={handleKeyDown}
                placeholder="Ask, capture, or talk to Vel…"
                enterKeyHint={submitOnEnter ? 'send' : undefined}
                data-vel-composer-input="true"
                rows={1}
                className={cn(
                  'vel-composer-floating-textarea min-w-0 flex-1 resize-none border-0 bg-transparent py-0 text-[13px] leading-6 focus:outline-none focus:ring-0 disabled:opacity-60',
                  explicitCommand ? "font-['JetBrainsMono_Nerd_Font',_'JetBrains_Mono',_monospace]" : null,
                )}
                disabled={interactionDisabled}
                style={{ scrollbarWidth: 'none', height: '1.5rem', maxHeight: '1.5rem' }}
              />
            </div>
            {voiceStatusLabel ? (
              <span
                role="status"
                aria-live="polite"
                className={cn(
                  'inline-flex shrink-0 items-center gap-1 rounded-full border px-2 py-1 text-[10px] font-medium uppercase tracking-[0.14em]',
                  isListening || voiceError
                    ? 'border-red-700/55 bg-red-950/35 text-red-200'
                    : 'border-[var(--vel-color-accent-border)] bg-[color:var(--vel-color-panel)]/88 text-[var(--vel-color-accent-soft)]',
                )}
              >
                <MicIcon size={11} />
                <span>{voiceStatusLabel}</span>
                {isListening ? (
                  <span className="font-mono tabular-nums text-[9px] text-current/80">
                    {formatVoiceClock(voiceElapsedMs)}
                  </span>
                ) : null}
                {pendingVoice && !isListening ? (
                  <button
                    type="button"
                    aria-label="Clear recorded voice draft"
                    onClick={() => {
                      pendingVoiceRef.current = null;
                      setPendingVoice(null);
                    }}
                    className="inline-flex h-3.5 w-3.5 items-center justify-center rounded-full text-current/80 transition hover:bg-white/10 hover:text-[var(--vel-color-text)]"
                  >
                    <CloseIcon size={10} />
                  </button>
                ) : null}
              </span>
            ) : null}
            {interimTranscript ? (
              <span className="max-w-[10rem] truncate text-[10px] uppercase tracking-[0.12em] text-[var(--vel-color-muted)]">
                {interimTranscript}
              </span>
            ) : null}
            <div className="flex shrink-0 items-center gap-1">
              {miniModeButtonEl}
              {micButtonEl}
              {sendButtonEl}
            </div>
          </div>
          </div>
          {commandHintPanel}
          {voiceError ? (
            <p className="mt-1.5 px-2 text-[11px] text-red-200" aria-live="polite">
              {voiceHint}
            </p>
          ) : null}
          </div>
        ) : (
          <>
            <div className={cn('flex min-w-0 flex-1 flex-col gap-1 transition-[opacity,filter] duration-150', disabled ? 'opacity-45 saturate-0 grayscale' : null)}>
              <div className={cn('relative', compactTui ? 'w-full' : 'w-full')}>
                <textarea
                  id={compactTui ? 'compact-tui-message-composer-input' : 'message-composer-input'}
                  name={compactTui ? 'compact-tui-message-composer-input' : 'message-composer-input'}
                  aria-label="Message composer"
                  value={text}
                  onChange={(e) => {
                    setText(e.target.value);
                    setCommandHistoryIndex(null);
                    setCommandMessage(null);
                    setCommandMessageError(false);
                    setError(null);
                  }}
                  onCompositionStart={() => {
                    composingRef.current = true;
                  }}
                  onCompositionEnd={() => {
                    composingRef.current = false;
                  }}
                  onKeyDown={handleKeyDown}
                  placeholder={compactTui ? 'Type a message…' : 'Ask, capture, or talk to Vel… (Enter to send, Shift+Enter for newline)'}
                  enterKeyHint={submitOnEnter ? 'send' : undefined}
                  rows={1}
                  className={cn(
                    compactFieldClass,
                    compactTui ? 'pr-7' : null,
                    explicitCommand ? "font-['JetBrainsMono_Nerd_Font',_'JetBrains_Mono',_monospace]" : null,
                  )}
                  disabled={interactionDisabled}
                  style={compactTui ? { scrollbarWidth: 'none', minHeight: '2rem' } : { scrollbarWidth: 'none' }}
                />
                {compactTui ? micButtonEl : null}
              </div>
              {compactTui ? <div className="h-px w-full bg-[var(--vel-color-border)]/28" aria-hidden /> : null}
              {compactTui ? (
                <div
                  className="flex items-center gap-1.5 px-0.5 text-[8px] uppercase tracking-[0.12em] text-[var(--vel-color-muted)]/80"
                  aria-live="polite"
                >
                  <SyncIcon
                    size={8}
                    className={cn(
                      'shrink-0',
                      sending
                        ? 'animate-spin text-[var(--vel-color-accent-soft)]'
                        : isListening
                          ? 'animate-spin text-[var(--vel-color-muted)]'
                          : 'text-[var(--vel-color-muted)]/55',
                    )}
                  />
                  <span>{compactTuiAgentStatus}</span>
                </div>
              ) : null}
              {interimTranscript && !hideHelperText ? (
                <p className={cn('text-zinc-500', compactTui ? 'text-[9px]' : compact ? 'text-[11px]' : 'text-xs')} aria-live="polite">
                  Listening locally… {interimTranscript}
                </p>
              ) : null}
              {!compactTui && !interimTranscript && !hideHelperText && !interactionDisabled ? (
                <p className={cn('text-zinc-500', compactTui ? 'text-[9px]' : compact ? 'text-[11px]' : 'text-xs')} aria-live="polite">
                  {voiceHint}
                </p>
              ) : null}
              {commandHintPanel}
            </div>
          </>
        )}
          {!floating && !compactTui && micButtonEl}
          {!floating && !compactTui && sendButtonEl}
        </div>
      </div>
  );
}
