async function fetchData(id) {
    const response = await fetch(`/api/items/${id}`);
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    return response.json();
}

async function fetchAll(ids) {
    const results = await Promise.all(ids.map(fetchData));
    return results.filter(Boolean);
}

fetchAll([1, 2, 3])
    .then((data) => console.log(data))
    .catch((err) => console.error(err));
