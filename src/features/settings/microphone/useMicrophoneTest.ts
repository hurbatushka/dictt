import { useEffect, useRef, useState } from "react";
import { api, listen, type MicrophoneTestResult } from "../../../shared/api";

export function useMicrophoneTest(microphone: string) {
  const [checking, setChecking] = useState(false);
  const [level, setLevel] = useState(0);
  const [result, setResult] = useState<MicrophoneTestResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [recordingUrl, setRecordingUrl] = useState<string | null>(null);
  const current = useRef("");
  const ready = useRef<Promise<void>>(Promise.resolve());

  useEffect(() => {
    setRecordingUrl(null);
    if (!result?.wavBase64) return;
    const bytes = Uint8Array.from(atob(result.wavBase64), (char) => char.charCodeAt(0));
    const url = URL.createObjectURL(new Blob([bytes], { type: "audio/wav" }));
    setRecordingUrl(url);
    return () => URL.revokeObjectURL(url);
  }, [result]);

  useEffect(() => {
    let dead = false;
    let off = () => {};
    ready.current = listen("microphone://test-level", (event) => {
      if (event.testId === current.current) setLevel(event.level);
    }).then((unsubscribe) => {
      if (dead) unsubscribe();
      else off = unsubscribe;
    });
    return () => {
      dead = true;
      off();
      const id = current.current;
      current.current = "";
      if (id) void api.stopMicrophoneTest(id).catch(() => {});
    };
  }, []);

  // biome-ignore lint/correctness/useExhaustiveDependencies: a result belongs to the selected microphone and must reset when it changes
  useEffect(() => {
    setResult(null);
    setError(null);
  }, [microphone]);

  const start = async () => {
    if (current.current) return;
    const id = crypto.randomUUID();
    current.current = id;
    setChecking(true);
    setResult(null);
    setError(null);
    setLevel(0);
    try {
      await ready.current;
      if (current.current !== id) return;
      const next = await api.testMicrophone(microphone, id);
      if (current.current === id) setResult(next);
    } catch (e) {
      if (current.current === id) setError(String(e));
    } finally {
      if (current.current === id) {
        current.current = "";
        setChecking(false);
        setLevel(0);
      }
    }
  };

  const stop = async () => {
    if (!current.current) return;
    try {
      await api.stopMicrophoneTest(current.current);
    } catch (e) {
      setError(String(e));
    }
  };

  return { checking, level, result, error, recordingUrl, start, stop };
}
