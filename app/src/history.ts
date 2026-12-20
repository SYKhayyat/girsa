// The return context behind *back* (D6).
//
// Following a link, a commentary, a contents row or a citation is a navigation:
// the reader was somewhere, with a panel open, and the new place is not what
// they meant to keep. A per-tab stack of return points makes going back a
// stack rather than a guess, and restoring the links panel at the passage it
// was showing is part of the same point as the passage itself.

/** Where the reader was, and what was open beside them. */
export interface ReturnPoint {
  /** The tab and focused pane they were reading. */
  tab: number;
  pane: number;
  slug: string;
  at: string | null;
  /** Whether the links panel was open, and the place it showed. */
  linksOpen: boolean;
  linksAt: string | null;
}

/** Two return points say the same thing — used to avoid a back press that goes nowhere. */
export function sameReturn(a: ReturnPoint, b: ReturnPoint): boolean {
  return (
    a.tab === b.tab &&
    a.pane === b.pane &&
    a.slug === b.slug &&
    a.at === b.at &&
    a.linksOpen === b.linksOpen &&
    a.linksAt === b.linksAt
  );
}

/** A bounded stack per tab. The newest point is last. */
export class Backs {
  private readonly stacks = new Map<number, ReturnPoint[]>();
  private readonly cap: number;

  constructor(cap = 40) {
    this.cap = Math.max(1, cap);
  }

  push(tab: number, point: ReturnPoint): void {
    const stack = this.stacks.get(tab) ?? [];
    const top = stack[stack.length - 1];
    if (top && sameReturn(top, point)) return;
    stack.push(point);
    while (stack.length > this.cap) stack.shift();
    this.stacks.set(tab, stack);
  }

  peek(tab: number): ReturnPoint | null {
    const stack = this.stacks.get(tab);
    return stack && stack.length > 0 ? stack[stack.length - 1]! : null;
  }

  pop(tab: number): ReturnPoint | null {
    const stack = this.stacks.get(tab);
    if (!stack || stack.length === 0) return null;
    const point = stack.pop()!;
    if (stack.length === 0) this.stacks.delete(tab);
    return point;
  }

  depth(tab: number): number {
    return this.stacks.get(tab)?.length ?? 0;
  }

  clear(tab?: number): void {
    if (tab === undefined) this.stacks.clear();
    else this.stacks.delete(tab);
  }
}
