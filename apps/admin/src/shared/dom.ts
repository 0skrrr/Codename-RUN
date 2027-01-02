type Child = Node | string | null | undefined | false;
type Properties<Tag extends keyof HTMLElementTagNameMap> = Partial<
  Omit<HTMLElementTagNameMap[Tag], "style" | "dataset" | "attributes">
> & { attributes?: Readonly<Record<string, string>> };

export function element<Tag extends keyof HTMLElementTagNameMap>(
  tag: Tag,
  properties: Properties<Tag> = {},
  ...children: Child[]
): HTMLElementTagNameMap[Tag] {
  const { attributes, ...rest } = properties;
  const created = Object.assign(document.createElement(tag), rest);
  for (const [name, value] of Object.entries<string>(attributes ?? {})) created.setAttribute(name, value);
  append(created, children);
  return created;
}

export function replaceChildren(parent: Element, ...children: Child[]): void {
  parent.replaceChildren();
  append(parent, children);
}

export function button(
  label: string,
  onClick: () => unknown,
  properties: Properties<"button"> = {},
): HTMLButtonElement {
  const created = element("button", { type: "button", ...properties }, label);
  created.addEventListener("click", () => void onClick());
  return created;
}

export function field(label: string, input: HTMLElement, hint = ""): HTMLLabelElement {
  return element(
    "label",
    { className: "field" },
    element("span", {}, label),
    input,
    hint !== "" && element("small", {}, hint),
  );
}

function append(parent: Element, children: readonly Child[]): void {
  for (const child of children) {
    if (child !== null && child !== undefined && child !== false) parent.append(child);
  }
}
