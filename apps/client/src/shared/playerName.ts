import type { PublicPlayer } from "./api/types.ts";
import { t } from "./i18n.ts";

export function playerName({ name, number }: Pick<PublicPlayer, "name" | "number">): string {
  return name ?? t("player.unnamed", { number: String(number) });
}
