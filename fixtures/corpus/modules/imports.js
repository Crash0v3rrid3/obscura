import Circle, { PI, area as computeArea } from "./exports.js";
import * as everything from "./exports.js";

const c = new Circle(2);
console.log(c.area(), PI, computeArea(3), everything.PI);
