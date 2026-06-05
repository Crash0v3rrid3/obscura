const user = { name: "alice", age: 30, address: { city: "NYC" } };
const { name, age, address: { city } } = user;

const arr = [1, 2, 3, 4, 5];
const [first, second, ...rest] = arr;

function greet({ name = "stranger", greeting = "hi" } = {}) {
    return `${greeting}, ${name}`;
}

console.log(name, age, city, first, second, rest, greet({ name: "bob" }));
