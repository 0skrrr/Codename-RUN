import "@fontsource-variable/lexend";
import { openArea } from "../src/features/map/board/area.ts";
import { GameMap } from "../src/features/map/gameMap.ts";
import { sampleGame } from "../src/features/map/sample/sampleGame.ts";
import type { ModeTheme } from "../src/shared/theme/types.ts";
import catalog from "../../../packages/live-settings/catalog/theme.json";
const q=new URLSearchParams(location.search);const mode=(q.get("mode")??"light") as "light"|"dark";
const theme:any={};
for(const g of catalog.groups) if(g.id.includes("{mode}")){let t=theme;for(const p of g.id.split(".").slice(2)) t=t[p]??={};for(const s of g.settings) t[s.name]=(s.default as any)[mode];}
const area=openArea(await (await fetch("/dev/zlin.json")).json());
const center:[number,number]=[17.6667,49.2265];
const t0=performance.now();
await document.fonts.load("14px 'Lexend Variable'");
const map=await GameMap.open(document.getElementById("map")!,{theme:theme as ModeTheme,center,zoom:Number(q.get("z")??14),attribution:"© OpenStreetMap"});
map.setArea(area);const s=sampleGame(area,center,Date.now());map.setTerritory(s.territory);map.setPlaces(s.places);map.setTrade(s.trade);
console.log("ready",performance.now()-t0);(window as any).ready=true;
