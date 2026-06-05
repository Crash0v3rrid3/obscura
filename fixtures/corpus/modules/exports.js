export const PI = 3.14159;
export function area(r) {
    return PI * r * r;
}
export class Circle {
    constructor(r) { this.r = r; }
    area() { return area(this.r); }
}
export default Circle;
