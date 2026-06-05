function classify(n) {
    if (n < 0) return "negative";
    else if (n === 0) return "zero";
    else if (n < 10) return "small";
    else if (n < 100) return "medium";
    else return "large";
}

function dayName(d) {
    switch (d) {
        case 0: return "Sun";
        case 1: return "Mon";
        case 2: return "Tue";
        case 3: return "Wed";
        case 4: return "Thu";
        case 5: return "Fri";
        case 6: return "Sat";
        default: return "?";
    }
}

console.log(classify(-1), classify(50), dayName(3));
