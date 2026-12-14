import { useCallback, useEffect, useState } from "react";
import {
  api,
  listen,
  type MeetingFile,
  type MeetingLine,
  type MeetingStatus,
} from "../../../shared/api";

export type MeetingApi = ReturnType<typeof useMeeting>;

/** Запись встречи: состояние, живые реплики, список файлов и ошибка. */
export function useMeeting() {
  const [status, setStatus] = useState<MeetingStatus>({ recording: false, systemAudio: false });
  const [lines, setLines] = useState<MeetingLine[]>([]);
  const [files, setFiles] = useState<MeetingFile[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [consentAsked, setConsentAsked] = useState(false);

  const reload = useCallback(() => {
    api.listMeetings().then(setFiles);
  }, []);

  useEffect(() => {
    let dead = false;
    const offs: (() => void)[] = [];
    const on = (p: Promise<() => void>) => p.then((u) => (dead ? u() : offs.push(u)));
    api.meetingStatus().then((s) => !dead && setStatus(s));
    reload();
    on(
      listen("meeting://status", (s) => {
        setStatus(s);
        if (s.recording) setError(null);
      }),
    );
    on(listen("meeting://line", (l) => setLines((prev) => [...prev, l].slice(-6))));
    on(listen("meeting://saved", () => reload()));
    on(listen("meeting://error", (e) => setError(e)));
    on(listen("meeting://consent", () => setConsentAsked(true)));
    return () => {
      dead = true;
      for (const u of offs) u();
    };
  }, [reload]);

  const start = useCallback(async () => {
    setBusy(true);
    setError(null);
    setLines([]);
    setConsentAsked(false);
    try {
      setStatus(await api.startMeeting());
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }, []);

  const stop = useCallback(() => {
    setStatus((s) => ({ ...s, recording: false }));
    api.stopMeeting();
  }, []);

  return { status, lines, files, error, busy, consentAsked, start, stop, reload };
}
