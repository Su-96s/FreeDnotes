import { useEffect, useRef } from "react";

/** value 变化时，以 delay 毫秒防抖后触发 callback；immediate=true 则首帧立即触发一次。 */
export function useDebouncedSave<T>(
  value: T,
  callback: (v: T) => void,
  delay = 500,
  immediateFirstFire = false,
) {
  const cbRef = useRef(callback);
  cbRef.current = callback;
  const timerRef = useRef<number | null>(null);
  const firedRef = useRef(false);

  useEffect(() => {
    if (timerRef.current !== null) {
      window.clearTimeout(timerRef.current);
    }
    if (immediateFirstFire && !firedRef.current) {
      firedRef.current = true;
      cbRef.current(value);
      return;
    }
    timerRef.current = window.setTimeout(() => {
      cbRef.current(value);
    }, delay);
    return () => {
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
      }
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [value, delay]);
}
