const sections = [
  heading(),
  variantSwitch(),
  goalSection(),
  comparisonSection(),
  mapSection(),
  chartSection(),
  cheatSection(),
  honestSection(),
  playerSection(),
  problemSection(),
  speedSection(),
];
document.getElementById("report").append(...sections.filter((section) => section !== null));
document.body.append(tooltip);
startMap();
