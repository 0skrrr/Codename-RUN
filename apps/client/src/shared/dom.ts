type Child = Node | string | null;
type Attributes = Readonly<Record<string, string | boolean | null>>;

export function el<Tag extends keyof HTMLElementTagNameMap>(
  tag: Tag,
  attributes: Attributes = {},
  ...children: Child[]
): HTMLElementTagNameMap[Tag] {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) {
    if (value === true) element.setAttribute(name, "");
    else if (typeof value === "string") element.setAttribute(name, value);
  }
  element.append(...children.filter((child) => child !== null));
  return element;
}

export function actionButton(
  text: string,
  onClick: () => void,
  attributes: Attributes = {},
): HTMLButtonElement {
  const button = el("button", { type: "button", ...attributes }, text);
  button.addEventListener("click", onClick);
  return button;
}

export function confirmButton(
  text: string,
  question: string,
  onConfirm: () => void,
  attributes: Attributes = {},
): HTMLButtonElement {
  let isAsking = false;
  const button = actionButton(
    text,
    () => {
      if (isAsking) return onConfirm();
      isAsking = true;
      button.textContent = question;
    },
    attributes,
  );
  button.addEventListener("blur", () => {
    isAsking = false;
    button.textContent = text;
  });
  return button;
}

export function setText(element: HTMLElement, text: string): void {
  if (element.textContent !== text) element.textContent = text;
}
