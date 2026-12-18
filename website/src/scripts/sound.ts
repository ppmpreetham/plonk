let sound: AudioContext | null = null;

export const plonk = (pitch = 880, level = 0.25) => {
  sound ??= new AudioContext();
  const tone = sound.createOscillator();
  const gain = sound.createGain();
  const now = sound.currentTime;
  tone.type = "sine";
  tone.frequency.setValueAtTime(pitch, now);
  tone.frequency.exponentialRampToValueAtTime(pitch / 4, now + 0.18);
  gain.gain.setValueAtTime(level, now);
  gain.gain.exponentialRampToValueAtTime(0.001, now + 0.25);
  tone.connect(gain).connect(sound.destination);
  tone.start(now);
  tone.stop(now + 0.26);
};
