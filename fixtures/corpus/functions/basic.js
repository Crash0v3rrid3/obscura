function add(a, b) {
    return a + b;
}

const multiply = function (a, b) {
    return a * b;
};

const subtract = (a, b) => a - b;

function fibonacci(n) {
    if (n <= 1) return n;
    return fibonacci(n - 1) + fibonacci(n - 2);
}

console.log(add(1, 2), multiply(3, 4), subtract(5, 1), fibonacci(10));
