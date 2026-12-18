const calm = () => matchMedia("(prefers-reduced-motion: reduce)").matches;

export const sleep = (ms: number) => new Promise<void>((done) => setTimeout(done, calm() ? Math.min(ms, 60) : ms));

export class Run {
  private id = 0;
  private live = 0;

  start() {
    this.id += 1;
    this.live = this.id;
  }

  stop() {
    this.id += 1;
  }

  check() {
    if (this.live !== this.id) throw new Error("stopped");
  }
}

interface Point {
  x: number;
  y: number;
}

const TRAIL = 18;

export const cursorKit = (desk: HTMLElement, cursor: Element, trail: HTMLElement, ripples: HTMLElement) => {
  const dots = Array.from({ length: TRAIL }, () => trail.appendChild(document.createElement("i")));
  const history: Point[] = Array.from({ length: TRAIL }, () => ({ x: 0, y: 0 }));
  let at: Point = { x: 0, y: 0 };
  let goal: Point = { x: 0, y: 0 };
  let moving = false;

  const draw = () => {
    (cursor as SVGElement).style.transform = `translate(${at.x - 5}px, ${at.y - 3}px)`;
    dots.forEach((dot, index) => {
      const point = history[index];
      const share = (index + 1) / TRAIL;
      const size = 2 + 6 * share;
      const far = Math.hypot(goal.x - point.x, goal.y - point.y);
      dot.style.width = dot.style.height = `${size}px`;
      dot.style.opacity = moving || far > 2 ? String(0.5 * share * share) : "0";
      dot.style.transform = `translate(${point.x - size / 2}px, ${point.y - size / 2}px)`;
    });
  };

  const frame = () => {
    const ease = calm() ? 1 : 0.14;
    at = { x: at.x + (goal.x - at.x) * ease, y: at.y + (goal.y - at.y) * ease };
    history.shift();
    history.push({ ...at });
    draw();
    const settled = history.every((point) => Math.hypot(goal.x - point.x, goal.y - point.y) < 0.5);
    if (moving || !settled) requestAnimationFrame(frame);
  };

  const spot = (element: Element): Point => {
    const box = desk.getBoundingClientRect();
    const rect = element.getBoundingClientRect();
    return { x: rect.left - box.left + Math.min(rect.width * 0.5, 60), y: rect.top - box.top + rect.height * 0.55 };
  };

  const go = async (element: Element, run: Run) => {
    goal = spot(element);
    moving = true;
    requestAnimationFrame(frame);
    for (let tries = 0; tries < 80 && Math.hypot(goal.x - at.x, goal.y - at.y) > 1.5; tries += 1) {
      await sleep(16);
      run.check();
    }
    moving = false;
  };

  return {
    rest() {
      const box = desk.getBoundingClientRect();
      at = goal = { x: box.width * 0.86, y: box.height * 0.72 };
      history.forEach((point) => Object.assign(point, at));
      draw();
    },
    hover: go,
    async click(element: Element, run: Run) {
      await go(element, run);
      await sleep(120);
      run.check();
      element.classList.add("pressed");
      const ring = document.createElement("i");
      ring.style.left = `${at.x}px`;
      ring.style.top = `${at.y}px`;
      ripples.append(ring);
      setTimeout(() => ring.remove(), 700);
      await sleep(140);
      element.classList.remove("pressed");
    },
  };
};

export const whenSeen = (element: Element, start: () => void, stop: () => void = () => {}) =>
  new IntersectionObserver(
    (seen) => (seen.some((entry) => entry.isIntersecting) ? start() : stop()),
    { threshold: 0.35 },
  ).observe(element);
