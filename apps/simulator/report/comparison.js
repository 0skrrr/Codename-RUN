const COMPARED_DAY_VALUES = ["ownedHexes", "landowners", "topPlayerPercent", "tradeRoutes", "deliveredGoods"];
const COMPARED_TOTALS = ["counted", "taken", "strengthened", "weakened"];

function comparedRows() {
  const last = (variant) => variant.days.at(-1);
  const total = (variant, name) => variant.days.reduce((sum, day) => sum + day[name], 0);
  const settings = [...new Set(report.variants.flatMap((variant) => Object.keys(variant.settings)))];
  const settingText = (variant, key) => (key in variant.settings ? JSON.stringify(variant.settings[key]) : t("compare.default"));
  return [
    ...settings.map((key) => ({ name: key, value: (variant) => settingText(variant, key) })),
    ...COMPARED_DAY_VALUES.map((name) => ({ name: t(`day.${name}`), value: (variant) => number(last(variant)[name]) })),
    ...COMPARED_TOTALS.map((name) => ({ name: t(`total.${name}`), value: (variant) => number(total(variant, name)) })),
    { name: t("goal.problems"), value: (variant) => number(variant.problemCount) },
  ];
}

function comparisonSection() {
  const columns = [
    { title: t("compare.measure"), value: (row) => row.name },
    ...report.variants.map((variant) => ({ title: variantName(variant), value: (row) => row.value(variant), isNumber: true })),
  ];
  const rows = comparedRows();
  return tableSection("compare", report.variants.length > 1, tableOf(columns, () => rows));
}
