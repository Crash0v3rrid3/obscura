const calculator = {
    value: 0,
    add(n) { this.value += n; return this; },
    sub(n) { this.value -= n; return this; },
    get result() { return this.value; },
    set result(v) { this.value = v; },
};

const computed = { ["key_" + 1]: "a", ["key_" + 2]: "b" };

console.log(calculator.add(5).sub(2).result, computed);
