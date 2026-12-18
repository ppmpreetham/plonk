const parts = (hex: string) => [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16));

const hex = (rgb: number[]) => `#${rgb.map((part) => Math.round(part).toString(16).padStart(2, "0")).join("")}`;

const linear = (part: number) => {
  const value = part / 255;
  return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
};

const luminance = (colour: string) => {
  const [r, g, b] = parts(colour).map(linear);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};

export const contrast = (one: string, other: string) => {
  const [a, b] = [luminance(one), luminance(other)];
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
};

export const mix = (from: string, to: string, share: number) => {
  const [a, b] = [parts(from), parts(to)];
  return hex(a.map((part, at) => part + (b[at] - part) * share));
};

export const legible = (colour: string, ground: string, need = 4.5) => {
  const away = contrast("#000000", ground) > contrast("#ffffff", ground) ? "#000000" : "#ffffff";
  for (let step = 0; step <= 50; step += 1) {
    const tried = mix(colour, away, step / 50);
    if (contrast(tried, ground) >= need) return tried;
  }
  return away;
};

const light = (colour: string) => {
  const [r, g, b] = parts(colour);
  return r * 0.299 + g * 0.587 + b * 0.114 > 140;
};

export const label = (fill: string) => (light(fill) ? "#111111" : "#ffffff");

export const sturdy = (fill: string) => legible(fill, label(fill));

export const status = { good: "#30d158", warn: "#ffd60a", bad: "#ff453a" };

export const notchTones = (ground: string, ink: string, accent: string) => {
  const solid = sturdy(accent);
  return {
    "--n-ground": ground,
    "--n-ink": ink,
    "--n-accent": accent,
    "--n-tint": legible(accent, ground),
    "--n-solid": solid,
    "--n-label": label(solid),
    "--n-good": legible(status.good, ground),
    "--n-warn": legible(status.warn, ground),
    "--n-bad": legible(status.bad, ground),
  };
};
