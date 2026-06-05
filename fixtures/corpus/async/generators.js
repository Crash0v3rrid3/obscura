function* range(start, end, step = 1) {
    for (let i = start; i < end; i += step) yield i;
}

async function* asyncRange(start, end) {
    for (let i = start; i < end; i++) {
        await Promise.resolve();
        yield i;
    }
}

(async () => {
    const sync = [...range(0, 5)];
    const out = [];
    for await (const v of asyncRange(0, 5)) out.push(v);
    console.log(sync, out);
})();
