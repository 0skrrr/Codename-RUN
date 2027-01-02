export interface HeapEntry {
  priority: number;
  value: number;
}

export class MinHeap {
  private readonly entries: HeapEntry[] = [];

  get size(): number {
    return this.entries.length;
  }

  push(entry: HeapEntry): void {
    this.entries.push(entry);
    let index = this.entries.length - 1;
    while (index > 0) {
      const parent = (index - 1) >> 1;
      if (this.priorityAt(parent) <= entry.priority) break;
      this.swap(index, parent);
      index = parent;
    }
  }

  pop(): HeapEntry | undefined {
    const top = this.entries[0];
    const last = this.entries.pop();
    if (top === undefined || last === undefined || this.entries.length === 0) return top;
    this.entries[0] = last;
    this.sinkFromTop();
    return top;
  }

  private sinkFromTop(): void {
    let index = 0;
    for (;;) {
      const smallest = this.smallestOfFamily(index);
      if (smallest === index) return;
      this.swap(index, smallest);
      index = smallest;
    }
  }

  private smallestOfFamily(index: number): number {
    let smallest = index;
    for (const child of [2 * index + 1, 2 * index + 2]) {
      if (child < this.entries.length && this.priorityAt(child) < this.priorityAt(smallest)) smallest = child;
    }
    return smallest;
  }

  private priorityAt(index: number): number {
    return this.entries[index]?.priority ?? Number.POSITIVE_INFINITY;
  }

  private swap(a: number, b: number): void {
    const first = this.entries[a] as HeapEntry;
    this.entries[a] = this.entries[b] as HeapEntry;
    this.entries[b] = first;
  }
}
