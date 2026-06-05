const greetings = ["hello", "hola", "bonjour", "hallo", "ciao", "olá", "namaste", "salam", "shalom"];
const error = "an unexpected error has occurred";
const longText = "the quick brown fox jumps over the lazy dog. " +
                 "pack my box with five dozen liquor jugs. " +
                 "the five boxing wizards jump quickly.";

function pickGreeting(i) {
    return greetings[i % greetings.length];
}

console.log(pickGreeting(2), error, longText.length);
