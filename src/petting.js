// Tells a caress from a pointer that is only passing, such as on the way to drag the cat.

const WAIT_MILLISECONDS = 600;
// A longer stop between two moves ends the stroke.
const PAUSE_MILLISECONDS = 300;

export function createPetting() {
  let startedAt = null;
  let movedAt = null;

  const reset = () => {
    startedAt = null;
  };

  return {
    reset,
    move(now, { overHead, buttons }) {
      if (!overHead || buttons !== 0) {
        reset();
        return false;
      }
      if (startedAt === null || now - movedAt > PAUSE_MILLISECONDS) startedAt = now;
      movedAt = now;
      return now - startedAt >= WAIT_MILLISECONDS;
    },
  };
}
