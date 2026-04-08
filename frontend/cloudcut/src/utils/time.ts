export function formatTime(ms: number): string {
  const totalSeconds = Math.floor(ms / 1000);
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;
  const milliseconds = Math.floor((ms % 1000) / 10);

  if (hours > 0) {
    return `${hours}:${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}.${milliseconds.toString().padStart(2, '0')}`;
  }
  return `${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}.${milliseconds.toString().padStart(2, '0')}`;
}

export function parseTime(timeStr: string): number {
  const parts = timeStr.split(':');
  if (parts.length === 3) {
    const [hours, minutes, seconds] = parts;
    const [secs, ms] = seconds.split('.');
    return (
      parseInt(hours) * 3600000 +
      parseInt(minutes) * 60000 +
      parseInt(secs) * 1000 +
      (ms ? parseInt(ms.padEnd(3, '0')) : 0)
    );
  }
  if (parts.length === 2) {
    const [minutes, seconds] = parts;
    const [secs, ms] = seconds.split('.');
    return (
      parseInt(minutes) * 60000 +
      parseInt(secs) * 1000 +
      (ms ? parseInt(ms.padEnd(3, '0')) : 0)
    );
  }
  return 0;
}

export function formatDuration(seconds: number): string {
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const secs = Math.floor(seconds % 60);

  if (hours > 0) {
    return `${hours}:${minutes.toString().padStart(2, '0')}:${secs.toString().padStart(2, '0')}`;
  }
  return `${minutes}:${secs.toString().padStart(2, '0')}`;
}

export function pixelsToMs(pixels: number, zoom: number): number {
  return (pixels / zoom) * 100;
}

export function msToPixels(ms: number, zoom: number): number {
  return (ms / 100) * zoom;
}

export function snapToGrid(value: number, gridSize: number = 100): number {
  return Math.round(value / gridSize) * gridSize;
}
