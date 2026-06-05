function sumTo(n) {
    let total = 0;
    for (let i = 1; i <= n; i++) total += i;
    return total;
}

function findFirst(arr, pred) {
    let i = 0;
    while (i < arr.length) {
        if (pred(arr[i])) return arr[i];
        i++;
    }
    return undefined;
}

function* take(iter, n) {
    let i = 0;
    for (const v of iter) {
        if (i++ >= n) break;
        yield v;
    }
}

console.log(sumTo(100), findFirst([1, 2, 3, 4], (x) => x % 2 === 0));
