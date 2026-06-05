class Counter {
    #count = 0;
    static #instances = 0;

    constructor() {
        Counter.#instances++;
    }

    increment() {
        this.#count++;
        return this.#count;
    }

    static get instances() {
        return Counter.#instances;
    }
}

const c = new Counter();
c.increment();
console.log(c.increment(), Counter.instances);
