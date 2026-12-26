// Twemoji single-codepoint emoji in the color pack, with names for search.
pub struct Emoji {
    pub ch: char,
    pub name: &'static str,
}

pub const EMOJIS: &[Emoji] = &[
    Emoji {
        ch: '\u{1f600}',
        name: "grinning face",
    },
    Emoji {
        ch: '\u{1f602}',
        name: "face with tears of joy",
    },
    Emoji {
        ch: '\u{1f60a}',
        name: "smiling face with smiling eyes",
    },
    Emoji {
        ch: '\u{1f60d}',
        name: "smiling face with heart-shaped eyes",
    },
    Emoji {
        ch: '\u{1f60e}',
        name: "smiling face with sunglasses",
    },
    Emoji {
        ch: '\u{1f914}',
        name: "thinking face",
    },
    Emoji {
        ch: '\u{1f605}',
        name: "smiling face with open mouth and cold sweat",
    },
    Emoji {
        ch: '\u{1f622}',
        name: "crying face",
    },
    Emoji {
        ch: '\u{1f621}',
        name: "pouting face",
    },
    Emoji {
        ch: '\u{1f634}',
        name: "sleeping face",
    },
    Emoji {
        ch: '\u{1f44d}',
        name: "thumbs up sign",
    },
    Emoji {
        ch: '\u{1f44e}',
        name: "thumbs down sign",
    },
    Emoji {
        ch: '\u{1f44c}',
        name: "ok hand sign",
    },
    Emoji {
        ch: '\u{1f64f}',
        name: "person with folded hands",
    },
    Emoji {
        ch: '\u{1f44f}',
        name: "clapping hands sign",
    },
    Emoji {
        ch: '\u{1f4aa}',
        name: "flexed biceps",
    },
    Emoji {
        ch: '\u{2764}',
        name: "heavy black heart",
    },
    Emoji {
        ch: '\u{1f525}',
        name: "fire",
    },
    Emoji {
        ch: '\u{1f389}',
        name: "party popper",
    },
    Emoji {
        ch: '\u{2705}',
        name: "white heavy check mark",
    },
    Emoji {
        ch: '\u{274c}',
        name: "cross mark",
    },
    Emoji {
        ch: '\u{26a0}',
        name: "warning sign",
    },
    Emoji {
        ch: '\u{2615}',
        name: "hot beverage",
    },
    Emoji {
        ch: '\u{1f680}',
        name: "rocket",
    },
    Emoji {
        ch: '\u{1f44b}',
        name: "waving hand sign",
    },
    Emoji {
        ch: '\u{1f609}',
        name: "winking face",
    },
    Emoji {
        ch: '\u{1f618}',
        name: "face throwing a kiss",
    },
    Emoji {
        ch: '\u{1f91d}',
        name: "handshake",
    },
    Emoji {
        ch: '\u{1f4af}',
        name: "hundred points symbol",
    },
    Emoji {
        ch: '\u{1f3b5}',
        name: "musical note",
    },
    Emoji {
        ch: '\u{a9}',
        name: "copyright sign",
    },
    Emoji {
        ch: '\u{ae}',
        name: "registered sign",
    },
    Emoji {
        ch: '\u{203c}',
        name: "double exclamation mark",
    },
    Emoji {
        ch: '\u{2049}',
        name: "exclamation question mark",
    },
    Emoji {
        ch: '\u{2122}',
        name: "trade mark sign",
    },
    Emoji {
        ch: '\u{2139}',
        name: "information source",
    },
    Emoji {
        ch: '\u{2194}',
        name: "left right arrow",
    },
    Emoji {
        ch: '\u{2195}',
        name: "up down arrow",
    },
    Emoji {
        ch: '\u{2196}',
        name: "north west arrow",
    },
    Emoji {
        ch: '\u{2197}',
        name: "north east arrow",
    },
    Emoji {
        ch: '\u{2198}',
        name: "south east arrow",
    },
    Emoji {
        ch: '\u{2199}',
        name: "south west arrow",
    },
    Emoji {
        ch: '\u{21a9}',
        name: "leftwards arrow with hook",
    },
    Emoji {
        ch: '\u{21aa}',
        name: "rightwards arrow with hook",
    },
    Emoji {
        ch: '\u{231a}',
        name: "watch",
    },
    Emoji {
        ch: '\u{231b}',
        name: "hourglass",
    },
    Emoji {
        ch: '\u{2328}',
        name: "keyboard",
    },
    Emoji {
        ch: '\u{23cf}',
        name: "eject button",
    },
    Emoji {
        ch: '\u{23e9}',
        name: "black right-pointing double triangle",
    },
    Emoji {
        ch: '\u{23ea}',
        name: "black left-pointing double triangle",
    },
    Emoji {
        ch: '\u{23eb}',
        name: "black up-pointing double triangle",
    },
    Emoji {
        ch: '\u{23ec}',
        name: "black down-pointing double triangle",
    },
    Emoji {
        ch: '\u{23ed}',
        name: "next track button",
    },
    Emoji {
        ch: '\u{23ee}',
        name: "last track button",
    },
    Emoji {
        ch: '\u{23ef}',
        name: "play or pause button",
    },
    Emoji {
        ch: '\u{23f0}',
        name: "alarm clock",
    },
    Emoji {
        ch: '\u{23f1}',
        name: "stopwatch",
    },
    Emoji {
        ch: '\u{23f2}',
        name: "timer clock",
    },
    Emoji {
        ch: '\u{23f3}',
        name: "hourglass with flowing sand",
    },
    Emoji {
        ch: '\u{23f8}',
        name: "pause button",
    },
    Emoji {
        ch: '\u{23f9}',
        name: "stop button",
    },
    Emoji {
        ch: '\u{23fa}',
        name: "record button",
    },
    Emoji {
        ch: '\u{24c2}',
        name: "circled latin capital letter m",
    },
    Emoji {
        ch: '\u{25aa}',
        name: "black small square",
    },
    Emoji {
        ch: '\u{25ab}',
        name: "white small square",
    },
    Emoji {
        ch: '\u{25b6}',
        name: "black right-pointing triangle",
    },
    Emoji {
        ch: '\u{25c0}',
        name: "black left-pointing triangle",
    },
    Emoji {
        ch: '\u{25fb}',
        name: "white medium square",
    },
    Emoji {
        ch: '\u{25fc}',
        name: "black medium square",
    },
    Emoji {
        ch: '\u{25fd}',
        name: "white medium small square",
    },
    Emoji {
        ch: '\u{25fe}',
        name: "black medium small square",
    },
    Emoji {
        ch: '\u{2600}',
        name: "black sun with rays",
    },
    Emoji {
        ch: '\u{2601}',
        name: "cloud",
    },
    Emoji {
        ch: '\u{2602}',
        name: "umbrella",
    },
    Emoji {
        ch: '\u{2603}',
        name: "snowman",
    },
    Emoji {
        ch: '\u{2604}',
        name: "comet",
    },
    Emoji {
        ch: '\u{260e}',
        name: "black telephone",
    },
    Emoji {
        ch: '\u{2611}',
        name: "ballot box with check",
    },
    Emoji {
        ch: '\u{2614}',
        name: "umbrella with rain drops",
    },
    Emoji {
        ch: '\u{2618}',
        name: "shamrock",
    },
    Emoji {
        ch: '\u{261d}',
        name: "white up pointing index",
    },
    Emoji {
        ch: '\u{2620}',
        name: "skull and crossbones",
    },
    Emoji {
        ch: '\u{2622}',
        name: "radioactive",
    },
    Emoji {
        ch: '\u{2623}',
        name: "biohazard",
    },
    Emoji {
        ch: '\u{2626}',
        name: "orthodox cross",
    },
    Emoji {
        ch: '\u{262a}',
        name: "star and crescent",
    },
    Emoji {
        ch: '\u{262e}',
        name: "peace symbol",
    },
    Emoji {
        ch: '\u{262f}',
        name: "yin yang",
    },
    Emoji {
        ch: '\u{2638}',
        name: "wheel of dharma",
    },
    Emoji {
        ch: '\u{2639}',
        name: "frowning face",
    },
    Emoji {
        ch: '\u{263a}',
        name: "white smiling face",
    },
    Emoji {
        ch: '\u{2640}',
        name: "female sign",
    },
    Emoji {
        ch: '\u{2642}',
        name: "male sign",
    },
    Emoji {
        ch: '\u{2648}',
        name: "aries",
    },
    Emoji {
        ch: '\u{2649}',
        name: "taurus",
    },
    Emoji {
        ch: '\u{264a}',
        name: "gemini",
    },
    Emoji {
        ch: '\u{264b}',
        name: "cancer",
    },
    Emoji {
        ch: '\u{264c}',
        name: "leo",
    },
    Emoji {
        ch: '\u{264d}',
        name: "virgo",
    },
    Emoji {
        ch: '\u{264e}',
        name: "libra",
    },
    Emoji {
        ch: '\u{264f}',
        name: "scorpius",
    },
    Emoji {
        ch: '\u{2650}',
        name: "sagittarius",
    },
    Emoji {
        ch: '\u{2651}',
        name: "capricorn",
    },
    Emoji {
        ch: '\u{2652}',
        name: "aquarius",
    },
    Emoji {
        ch: '\u{2653}',
        name: "pisces",
    },
    Emoji {
        ch: '\u{265f}',
        name: "chess pawn",
    },
    Emoji {
        ch: '\u{2660}',
        name: "black spade suit",
    },
    Emoji {
        ch: '\u{2663}',
        name: "black club suit",
    },
    Emoji {
        ch: '\u{2665}',
        name: "black heart suit",
    },
    Emoji {
        ch: '\u{2666}',
        name: "black diamond suit",
    },
    Emoji {
        ch: '\u{2668}',
        name: "hot springs",
    },
    Emoji {
        ch: '\u{267b}',
        name: "black universal recycling symbol",
    },
    Emoji {
        ch: '\u{267e}',
        name: "infinity",
    },
    Emoji {
        ch: '\u{267f}',
        name: "wheelchair symbol",
    },
    Emoji {
        ch: '\u{2692}',
        name: "hammer and pick",
    },
    Emoji {
        ch: '\u{2693}',
        name: "anchor",
    },
    Emoji {
        ch: '\u{2694}',
        name: "crossed swords",
    },
    Emoji {
        ch: '\u{2695}',
        name: "medical symbol",
    },
    Emoji {
        ch: '\u{2696}',
        name: "balance scale",
    },
    Emoji {
        ch: '\u{2697}',
        name: "alembic",
    },
    Emoji {
        ch: '\u{2699}',
        name: "gear",
    },
    Emoji {
        ch: '\u{269b}',
        name: "atom symbol",
    },
    Emoji {
        ch: '\u{269c}',
        name: "fleur-de-lis",
    },
    Emoji {
        ch: '\u{26a1}',
        name: "high voltage sign",
    },
    Emoji {
        ch: '\u{26a7}',
        name: "transgender symbol",
    },
    Emoji {
        ch: '\u{26aa}',
        name: "medium white circle",
    },
    Emoji {
        ch: '\u{26ab}',
        name: "medium black circle",
    },
    Emoji {
        ch: '\u{26b0}',
        name: "coffin",
    },
    Emoji {
        ch: '\u{26b1}',
        name: "funeral urn",
    },
    Emoji {
        ch: '\u{26bd}',
        name: "soccer ball",
    },
    Emoji {
        ch: '\u{26be}',
        name: "baseball",
    },
    Emoji {
        ch: '\u{26c4}',
        name: "snowman without snow",
    },
    Emoji {
        ch: '\u{26c5}',
        name: "sun behind cloud",
    },
    Emoji {
        ch: '\u{26c8}',
        name: "cloud with lightning and rain",
    },
    Emoji {
        ch: '\u{26ce}',
        name: "ophiuchus",
    },
    Emoji {
        ch: '\u{26cf}',
        name: "pick",
    },
    Emoji {
        ch: '\u{26d1}',
        name: "rescue worker’s helmet",
    },
    Emoji {
        ch: '\u{26d3}',
        name: "chains",
    },
    Emoji {
        ch: '\u{26d4}',
        name: "no entry",
    },
    Emoji {
        ch: '\u{26e9}',
        name: "shinto shrine",
    },
    Emoji {
        ch: '\u{26ea}',
        name: "church",
    },
    Emoji {
        ch: '\u{26f0}',
        name: "mountain",
    },
    Emoji {
        ch: '\u{26f1}',
        name: "umbrella on ground",
    },
    Emoji {
        ch: '\u{26f2}',
        name: "fountain",
    },
    Emoji {
        ch: '\u{26f3}',
        name: "flag in hole",
    },
    Emoji {
        ch: '\u{26f4}',
        name: "ferry",
    },
    Emoji {
        ch: '\u{26f5}',
        name: "sailboat",
    },
    Emoji {
        ch: '\u{26f7}',
        name: "skier",
    },
    Emoji {
        ch: '\u{26f8}',
        name: "ice skate",
    },
    Emoji {
        ch: '\u{26f9}',
        name: "person bouncing ball",
    },
    Emoji {
        ch: '\u{26fa}',
        name: "tent",
    },
    Emoji {
        ch: '\u{26fd}',
        name: "fuel pump",
    },
    Emoji {
        ch: '\u{2702}',
        name: "black scissors",
    },
    Emoji {
        ch: '\u{2708}',
        name: "airplane",
    },
    Emoji {
        ch: '\u{2709}',
        name: "envelope",
    },
    Emoji {
        ch: '\u{270a}',
        name: "raised fist",
    },
    Emoji {
        ch: '\u{270b}',
        name: "raised hand",
    },
    Emoji {
        ch: '\u{270c}',
        name: "victory hand",
    },
    Emoji {
        ch: '\u{270d}',
        name: "writing hand",
    },
    Emoji {
        ch: '\u{270f}',
        name: "pencil",
    },
    Emoji {
        ch: '\u{2712}',
        name: "black nib",
    },
    Emoji {
        ch: '\u{2714}',
        name: "heavy check mark",
    },
    Emoji {
        ch: '\u{2716}',
        name: "heavy multiplication x",
    },
    Emoji {
        ch: '\u{271d}',
        name: "latin cross",
    },
    Emoji {
        ch: '\u{2721}',
        name: "star of david",
    },
    Emoji {
        ch: '\u{2728}',
        name: "sparkles",
    },
    Emoji {
        ch: '\u{2733}',
        name: "eight spoked asterisk",
    },
    Emoji {
        ch: '\u{2734}',
        name: "eight pointed black star",
    },
    Emoji {
        ch: '\u{2744}',
        name: "snowflake",
    },
    Emoji {
        ch: '\u{2747}',
        name: "sparkle",
    },
    Emoji {
        ch: '\u{274e}',
        name: "negative squared cross mark",
    },
    Emoji {
        ch: '\u{2753}',
        name: "black question mark ornament",
    },
    Emoji {
        ch: '\u{2754}',
        name: "white question mark ornament",
    },
    Emoji {
        ch: '\u{2755}',
        name: "white exclamation mark ornament",
    },
    Emoji {
        ch: '\u{2757}',
        name: "heavy exclamation mark symbol",
    },
    Emoji {
        ch: '\u{2763}',
        name: "heart exclamation",
    },
    Emoji {
        ch: '\u{2795}',
        name: "heavy plus sign",
    },
    Emoji {
        ch: '\u{2796}',
        name: "heavy minus sign",
    },
    Emoji {
        ch: '\u{2797}',
        name: "heavy division sign",
    },
    Emoji {
        ch: '\u{27a1}',
        name: "black rightwards arrow",
    },
    Emoji {
        ch: '\u{27b0}',
        name: "curly loop",
    },
    Emoji {
        ch: '\u{27bf}',
        name: "double curly loop",
    },
    Emoji {
        ch: '\u{2934}',
        name: "arrow pointing rightwards then curving upwards",
    },
    Emoji {
        ch: '\u{2935}',
        name: "arrow pointing rightwards then curving downwards",
    },
    Emoji {
        ch: '\u{2b05}',
        name: "leftwards black arrow",
    },
    Emoji {
        ch: '\u{2b06}',
        name: "upwards black arrow",
    },
    Emoji {
        ch: '\u{2b07}',
        name: "downwards black arrow",
    },
    Emoji {
        ch: '\u{2b1b}',
        name: "black large square",
    },
    Emoji {
        ch: '\u{2b1c}',
        name: "white large square",
    },
    Emoji {
        ch: '\u{2b50}',
        name: "white medium star",
    },
    Emoji {
        ch: '\u{2b55}',
        name: "heavy large circle",
    },
    Emoji {
        ch: '\u{3030}',
        name: "wavy dash",
    },
    Emoji {
        ch: '\u{303d}',
        name: "part alternation mark",
    },
    Emoji {
        ch: '\u{3297}',
        name: "circled ideograph congratulation",
    },
    Emoji {
        ch: '\u{3299}',
        name: "circled ideograph secret",
    },
    Emoji {
        ch: '\u{1f004}',
        name: "mahjong tile red dragon",
    },
    Emoji {
        ch: '\u{1f0cf}',
        name: "playing card black joker",
    },
    Emoji {
        ch: '\u{1f170}',
        name: "negative squared latin capital letter a",
    },
    Emoji {
        ch: '\u{1f171}',
        name: "negative squared latin capital letter b",
    },
    Emoji {
        ch: '\u{1f17e}',
        name: "negative squared latin capital letter o",
    },
    Emoji {
        ch: '\u{1f17f}',
        name: "negative squared latin capital letter p",
    },
    Emoji {
        ch: '\u{1f18e}',
        name: "negative squared ab",
    },
    Emoji {
        ch: '\u{1f191}',
        name: "squared cl",
    },
    Emoji {
        ch: '\u{1f192}',
        name: "squared cool",
    },
    Emoji {
        ch: '\u{1f193}',
        name: "squared free",
    },
    Emoji {
        ch: '\u{1f194}',
        name: "squared id",
    },
    Emoji {
        ch: '\u{1f195}',
        name: "squared new",
    },
    Emoji {
        ch: '\u{1f196}',
        name: "squared ng",
    },
    Emoji {
        ch: '\u{1f197}',
        name: "squared ok",
    },
    Emoji {
        ch: '\u{1f198}',
        name: "squared sos",
    },
    Emoji {
        ch: '\u{1f199}',
        name: "squared up with exclamation mark",
    },
    Emoji {
        ch: '\u{1f19a}',
        name: "squared vs",
    },
    Emoji {
        ch: '\u{1f201}',
        name: "squared katakana koko",
    },
    Emoji {
        ch: '\u{1f202}',
        name: "squared katakana sa",
    },
    Emoji {
        ch: '\u{1f21a}',
        name: "squared cjk unified ideograph-7121",
    },
    Emoji {
        ch: '\u{1f22f}',
        name: "squared cjk unified ideograph-6307",
    },
    Emoji {
        ch: '\u{1f232}',
        name: "squared cjk unified ideograph-7981",
    },
    Emoji {
        ch: '\u{1f233}',
        name: "squared cjk unified ideograph-7a7a",
    },
    Emoji {
        ch: '\u{1f234}',
        name: "squared cjk unified ideograph-5408",
    },
    Emoji {
        ch: '\u{1f235}',
        name: "squared cjk unified ideograph-6e80",
    },
    Emoji {
        ch: '\u{1f236}',
        name: "squared cjk unified ideograph-6709",
    },
    Emoji {
        ch: '\u{1f237}',
        name: "squared cjk unified ideograph-6708",
    },
    Emoji {
        ch: '\u{1f238}',
        name: "squared cjk unified ideograph-7533",
    },
    Emoji {
        ch: '\u{1f239}',
        name: "squared cjk unified ideograph-5272",
    },
    Emoji {
        ch: '\u{1f23a}',
        name: "squared cjk unified ideograph-55b6",
    },
    Emoji {
        ch: '\u{1f250}',
        name: "circled ideograph advantage",
    },
    Emoji {
        ch: '\u{1f251}',
        name: "circled ideograph accept",
    },
    Emoji {
        ch: '\u{1f300}',
        name: "cyclone",
    },
    Emoji {
        ch: '\u{1f301}',
        name: "foggy",
    },
    Emoji {
        ch: '\u{1f302}',
        name: "closed umbrella",
    },
    Emoji {
        ch: '\u{1f303}',
        name: "night with stars",
    },
    Emoji {
        ch: '\u{1f304}',
        name: "sunrise over mountains",
    },
    Emoji {
        ch: '\u{1f305}',
        name: "sunrise",
    },
    Emoji {
        ch: '\u{1f306}',
        name: "cityscape at dusk",
    },
    Emoji {
        ch: '\u{1f307}',
        name: "sunset over buildings",
    },
    Emoji {
        ch: '\u{1f308}',
        name: "rainbow",
    },
    Emoji {
        ch: '\u{1f309}',
        name: "bridge at night",
    },
    Emoji {
        ch: '\u{1f30a}',
        name: "water wave",
    },
    Emoji {
        ch: '\u{1f30b}',
        name: "volcano",
    },
    Emoji {
        ch: '\u{1f30c}',
        name: "milky way",
    },
    Emoji {
        ch: '\u{1f30d}',
        name: "earth globe europe-africa",
    },
    Emoji {
        ch: '\u{1f30e}',
        name: "earth globe americas",
    },
    Emoji {
        ch: '\u{1f30f}',
        name: "earth globe asia-australia",
    },
    Emoji {
        ch: '\u{1f310}',
        name: "globe with meridians",
    },
    Emoji {
        ch: '\u{1f311}',
        name: "new moon symbol",
    },
    Emoji {
        ch: '\u{1f312}',
        name: "waxing crescent moon symbol",
    },
    Emoji {
        ch: '\u{1f313}',
        name: "first quarter moon symbol",
    },
    Emoji {
        ch: '\u{1f314}',
        name: "waxing gibbous moon symbol",
    },
    Emoji {
        ch: '\u{1f315}',
        name: "full moon symbol",
    },
    Emoji {
        ch: '\u{1f316}',
        name: "waning gibbous moon symbol",
    },
    Emoji {
        ch: '\u{1f317}',
        name: "last quarter moon symbol",
    },
    Emoji {
        ch: '\u{1f318}',
        name: "waning crescent moon symbol",
    },
    Emoji {
        ch: '\u{1f319}',
        name: "crescent moon",
    },
    Emoji {
        ch: '\u{1f31a}',
        name: "new moon with face",
    },
    Emoji {
        ch: '\u{1f31b}',
        name: "first quarter moon with face",
    },
    Emoji {
        ch: '\u{1f31c}',
        name: "last quarter moon with face",
    },
    Emoji {
        ch: '\u{1f31d}',
        name: "full moon with face",
    },
    Emoji {
        ch: '\u{1f31e}',
        name: "sun with face",
    },
    Emoji {
        ch: '\u{1f31f}',
        name: "glowing star",
    },
    Emoji {
        ch: '\u{1f320}',
        name: "shooting star",
    },
    Emoji {
        ch: '\u{1f321}',
        name: "thermometer",
    },
    Emoji {
        ch: '\u{1f324}',
        name: "sun behind small cloud",
    },
    Emoji {
        ch: '\u{1f325}',
        name: "sun behind large cloud",
    },
    Emoji {
        ch: '\u{1f326}',
        name: "sun behind rain cloud",
    },
    Emoji {
        ch: '\u{1f327}',
        name: "cloud with rain",
    },
    Emoji {
        ch: '\u{1f328}',
        name: "cloud with snow",
    },
    Emoji {
        ch: '\u{1f329}',
        name: "cloud with lightning",
    },
    Emoji {
        ch: '\u{1f32a}',
        name: "tornado",
    },
    Emoji {
        ch: '\u{1f32b}',
        name: "fog",
    },
    Emoji {
        ch: '\u{1f32c}',
        name: "wind face",
    },
    Emoji {
        ch: '\u{1f32d}',
        name: "hot dog",
    },
    Emoji {
        ch: '\u{1f32e}',
        name: "taco",
    },
    Emoji {
        ch: '\u{1f32f}',
        name: "burrito",
    },
    Emoji {
        ch: '\u{1f330}',
        name: "chestnut",
    },
    Emoji {
        ch: '\u{1f331}',
        name: "seedling",
    },
    Emoji {
        ch: '\u{1f332}',
        name: "evergreen tree",
    },
    Emoji {
        ch: '\u{1f333}',
        name: "deciduous tree",
    },
    Emoji {
        ch: '\u{1f334}',
        name: "palm tree",
    },
    Emoji {
        ch: '\u{1f335}',
        name: "cactus",
    },
    Emoji {
        ch: '\u{1f336}',
        name: "hot pepper",
    },
    Emoji {
        ch: '\u{1f337}',
        name: "tulip",
    },
    Emoji {
        ch: '\u{1f338}',
        name: "cherry blossom",
    },
    Emoji {
        ch: '\u{1f339}',
        name: "rose",
    },
    Emoji {
        ch: '\u{1f33a}',
        name: "hibiscus",
    },
    Emoji {
        ch: '\u{1f33b}',
        name: "sunflower",
    },
    Emoji {
        ch: '\u{1f33c}',
        name: "blossom",
    },
    Emoji {
        ch: '\u{1f33d}',
        name: "ear of maize",
    },
    Emoji {
        ch: '\u{1f33e}',
        name: "ear of rice",
    },
    Emoji {
        ch: '\u{1f33f}',
        name: "herb",
    },
    Emoji {
        ch: '\u{1f340}',
        name: "four leaf clover",
    },
    Emoji {
        ch: '\u{1f341}',
        name: "maple leaf",
    },
    Emoji {
        ch: '\u{1f342}',
        name: "fallen leaf",
    },
    Emoji {
        ch: '\u{1f343}',
        name: "leaf fluttering in wind",
    },
    Emoji {
        ch: '\u{1f344}',
        name: "mushroom",
    },
    Emoji {
        ch: '\u{1f345}',
        name: "tomato",
    },
    Emoji {
        ch: '\u{1f346}',
        name: "aubergine",
    },
    Emoji {
        ch: '\u{1f347}',
        name: "grapes",
    },
    Emoji {
        ch: '\u{1f348}',
        name: "melon",
    },
    Emoji {
        ch: '\u{1f349}',
        name: "watermelon",
    },
    Emoji {
        ch: '\u{1f34a}',
        name: "tangerine",
    },
    Emoji {
        ch: '\u{1f34b}',
        name: "lemon",
    },
    Emoji {
        ch: '\u{1f34c}',
        name: "banana",
    },
    Emoji {
        ch: '\u{1f34d}',
        name: "pineapple",
    },
    Emoji {
        ch: '\u{1f34e}',
        name: "red apple",
    },
    Emoji {
        ch: '\u{1f34f}',
        name: "green apple",
    },
    Emoji {
        ch: '\u{1f350}',
        name: "pear",
    },
    Emoji {
        ch: '\u{1f351}',
        name: "peach",
    },
    Emoji {
        ch: '\u{1f352}',
        name: "cherries",
    },
    Emoji {
        ch: '\u{1f353}',
        name: "strawberry",
    },
    Emoji {
        ch: '\u{1f354}',
        name: "hamburger",
    },
    Emoji {
        ch: '\u{1f355}',
        name: "slice of pizza",
    },
    Emoji {
        ch: '\u{1f356}',
        name: "meat on bone",
    },
    Emoji {
        ch: '\u{1f357}',
        name: "poultry leg",
    },
    Emoji {
        ch: '\u{1f358}',
        name: "rice cracker",
    },
    Emoji {
        ch: '\u{1f359}',
        name: "rice ball",
    },
    Emoji {
        ch: '\u{1f35a}',
        name: "cooked rice",
    },
    Emoji {
        ch: '\u{1f35b}',
        name: "curry and rice",
    },
    Emoji {
        ch: '\u{1f35c}',
        name: "steaming bowl",
    },
    Emoji {
        ch: '\u{1f35d}',
        name: "spaghetti",
    },
    Emoji {
        ch: '\u{1f35e}',
        name: "bread",
    },
    Emoji {
        ch: '\u{1f35f}',
        name: "french fries",
    },
    Emoji {
        ch: '\u{1f360}',
        name: "roasted sweet potato",
    },
    Emoji {
        ch: '\u{1f361}',
        name: "dango",
    },
    Emoji {
        ch: '\u{1f362}',
        name: "oden",
    },
    Emoji {
        ch: '\u{1f363}',
        name: "sushi",
    },
    Emoji {
        ch: '\u{1f364}',
        name: "fried shrimp",
    },
    Emoji {
        ch: '\u{1f365}',
        name: "fish cake with swirl design",
    },
    Emoji {
        ch: '\u{1f366}',
        name: "soft ice cream",
    },
    Emoji {
        ch: '\u{1f367}',
        name: "shaved ice",
    },
    Emoji {
        ch: '\u{1f368}',
        name: "ice cream",
    },
    Emoji {
        ch: '\u{1f369}',
        name: "doughnut",
    },
    Emoji {
        ch: '\u{1f36a}',
        name: "cookie",
    },
    Emoji {
        ch: '\u{1f36b}',
        name: "chocolate bar",
    },
    Emoji {
        ch: '\u{1f36c}',
        name: "candy",
    },
    Emoji {
        ch: '\u{1f36d}',
        name: "lollipop",
    },
    Emoji {
        ch: '\u{1f36e}',
        name: "custard",
    },
    Emoji {
        ch: '\u{1f36f}',
        name: "honey pot",
    },
    Emoji {
        ch: '\u{1f370}',
        name: "shortcake",
    },
    Emoji {
        ch: '\u{1f371}',
        name: "bento box",
    },
    Emoji {
        ch: '\u{1f372}',
        name: "pot of food",
    },
    Emoji {
        ch: '\u{1f373}',
        name: "cooking",
    },
    Emoji {
        ch: '\u{1f374}',
        name: "fork and knife",
    },
    Emoji {
        ch: '\u{1f375}',
        name: "teacup without handle",
    },
    Emoji {
        ch: '\u{1f376}',
        name: "sake bottle and cup",
    },
    Emoji {
        ch: '\u{1f377}',
        name: "wine glass",
    },
    Emoji {
        ch: '\u{1f378}',
        name: "cocktail glass",
    },
    Emoji {
        ch: '\u{1f379}',
        name: "tropical drink",
    },
    Emoji {
        ch: '\u{1f37a}',
        name: "beer mug",
    },
    Emoji {
        ch: '\u{1f37b}',
        name: "clinking beer mugs",
    },
    Emoji {
        ch: '\u{1f37c}',
        name: "baby bottle",
    },
    Emoji {
        ch: '\u{1f37d}',
        name: "fork and knife with plate",
    },
    Emoji {
        ch: '\u{1f37e}',
        name: "bottle with popping cork",
    },
    Emoji {
        ch: '\u{1f37f}',
        name: "popcorn",
    },
    Emoji {
        ch: '\u{1f380}',
        name: "ribbon",
    },
    Emoji {
        ch: '\u{1f381}',
        name: "wrapped present",
    },
    Emoji {
        ch: '\u{1f382}',
        name: "birthday cake",
    },
    Emoji {
        ch: '\u{1f383}',
        name: "jack-o-lantern",
    },
    Emoji {
        ch: '\u{1f384}',
        name: "christmas tree",
    },
    Emoji {
        ch: '\u{1f385}',
        name: "father christmas",
    },
    Emoji {
        ch: '\u{1f386}',
        name: "fireworks",
    },
    Emoji {
        ch: '\u{1f387}',
        name: "firework sparkler",
    },
    Emoji {
        ch: '\u{1f388}',
        name: "balloon",
    },
    Emoji {
        ch: '\u{1f38a}',
        name: "confetti ball",
    },
    Emoji {
        ch: '\u{1f38b}',
        name: "tanabata tree",
    },
    Emoji {
        ch: '\u{1f38c}',
        name: "crossed flags",
    },
    Emoji {
        ch: '\u{1f38d}',
        name: "pine decoration",
    },
    Emoji {
        ch: '\u{1f38e}',
        name: "japanese dolls",
    },
    Emoji {
        ch: '\u{1f38f}',
        name: "carp streamer",
    },
    Emoji {
        ch: '\u{1f390}',
        name: "wind chime",
    },
    Emoji {
        ch: '\u{1f391}',
        name: "moon viewing ceremony",
    },
    Emoji {
        ch: '\u{1f392}',
        name: "school satchel",
    },
    Emoji {
        ch: '\u{1f393}',
        name: "graduation cap",
    },
    Emoji {
        ch: '\u{1f396}',
        name: "military medal",
    },
    Emoji {
        ch: '\u{1f397}',
        name: "reminder ribbon",
    },
    Emoji {
        ch: '\u{1f399}',
        name: "studio microphone",
    },
    Emoji {
        ch: '\u{1f39a}',
        name: "level slider",
    },
    Emoji {
        ch: '\u{1f39b}',
        name: "control knobs",
    },
    Emoji {
        ch: '\u{1f39e}',
        name: "film frames",
    },
    Emoji {
        ch: '\u{1f39f}',
        name: "admission tickets",
    },
    Emoji {
        ch: '\u{1f3a0}',
        name: "carousel horse",
    },
    Emoji {
        ch: '\u{1f3a1}',
        name: "ferris wheel",
    },
    Emoji {
        ch: '\u{1f3a2}',
        name: "roller coaster",
    },
    Emoji {
        ch: '\u{1f3a3}',
        name: "fishing pole and fish",
    },
    Emoji {
        ch: '\u{1f3a4}',
        name: "microphone",
    },
    Emoji {
        ch: '\u{1f3a5}',
        name: "movie camera",
    },
    Emoji {
        ch: '\u{1f3a6}',
        name: "cinema",
    },
    Emoji {
        ch: '\u{1f3a7}',
        name: "headphone",
    },
    Emoji {
        ch: '\u{1f3a8}',
        name: "artist palette",
    },
    Emoji {
        ch: '\u{1f3a9}',
        name: "top hat",
    },
    Emoji {
        ch: '\u{1f3aa}',
        name: "circus tent",
    },
    Emoji {
        ch: '\u{1f3ab}',
        name: "ticket",
    },
    Emoji {
        ch: '\u{1f3ac}',
        name: "clapper board",
    },
    Emoji {
        ch: '\u{1f3ad}',
        name: "performing arts",
    },
    Emoji {
        ch: '\u{1f3ae}',
        name: "video game",
    },
    Emoji {
        ch: '\u{1f3af}',
        name: "direct hit",
    },
    Emoji {
        ch: '\u{1f3b0}',
        name: "slot machine",
    },
    Emoji {
        ch: '\u{1f3b1}',
        name: "billiards",
    },
    Emoji {
        ch: '\u{1f3b2}',
        name: "game die",
    },
    Emoji {
        ch: '\u{1f3b3}',
        name: "bowling",
    },
    Emoji {
        ch: '\u{1f3b4}',
        name: "flower playing cards",
    },
    Emoji {
        ch: '\u{1f3b6}',
        name: "multiple musical notes",
    },
    Emoji {
        ch: '\u{1f3b7}',
        name: "saxophone",
    },
    Emoji {
        ch: '\u{1f3b8}',
        name: "guitar",
    },
    Emoji {
        ch: '\u{1f3b9}',
        name: "musical keyboard",
    },
    Emoji {
        ch: '\u{1f3ba}',
        name: "trumpet",
    },
    Emoji {
        ch: '\u{1f3bb}',
        name: "violin",
    },
    Emoji {
        ch: '\u{1f3bc}',
        name: "musical score",
    },
    Emoji {
        ch: '\u{1f3bd}',
        name: "running shirt with sash",
    },
    Emoji {
        ch: '\u{1f3be}',
        name: "tennis racquet and ball",
    },
    Emoji {
        ch: '\u{1f3bf}',
        name: "ski and ski boot",
    },
    Emoji {
        ch: '\u{1f3c0}',
        name: "basketball and hoop",
    },
    Emoji {
        ch: '\u{1f3c1}',
        name: "chequered flag",
    },
    Emoji {
        ch: '\u{1f3c2}',
        name: "snowboarder",
    },
    Emoji {
        ch: '\u{1f3c3}',
        name: "runner",
    },
    Emoji {
        ch: '\u{1f3c4}',
        name: "surfer",
    },
    Emoji {
        ch: '\u{1f3c5}',
        name: "sports medal",
    },
    Emoji {
        ch: '\u{1f3c6}',
        name: "trophy",
    },
    Emoji {
        ch: '\u{1f3c7}',
        name: "horse racing",
    },
    Emoji {
        ch: '\u{1f3c8}',
        name: "american football",
    },
    Emoji {
        ch: '\u{1f3c9}',
        name: "rugby football",
    },
    Emoji {
        ch: '\u{1f3ca}',
        name: "swimmer",
    },
    Emoji {
        ch: '\u{1f3cb}',
        name: "person lifting weights",
    },
    Emoji {
        ch: '\u{1f3cc}',
        name: "person golfing",
    },
    Emoji {
        ch: '\u{1f3cd}',
        name: "motorcycle",
    },
    Emoji {
        ch: '\u{1f3ce}',
        name: "racing car",
    },
    Emoji {
        ch: '\u{1f3cf}',
        name: "cricket bat and ball",
    },
    Emoji {
        ch: '\u{1f3d0}',
        name: "volleyball",
    },
    Emoji {
        ch: '\u{1f3d1}',
        name: "field hockey stick and ball",
    },
    Emoji {
        ch: '\u{1f3d2}',
        name: "ice hockey stick and puck",
    },
    Emoji {
        ch: '\u{1f3d3}',
        name: "table tennis paddle and ball",
    },
    Emoji {
        ch: '\u{1f3d4}',
        name: "snow-capped mountain",
    },
    Emoji {
        ch: '\u{1f3d5}',
        name: "camping",
    },
    Emoji {
        ch: '\u{1f3d6}',
        name: "beach with umbrella",
    },
    Emoji {
        ch: '\u{1f3d7}',
        name: "building construction",
    },
    Emoji {
        ch: '\u{1f3d8}',
        name: "houses",
    },
    Emoji {
        ch: '\u{1f3d9}',
        name: "cityscape",
    },
    Emoji {
        ch: '\u{1f3da}',
        name: "derelict house",
    },
    Emoji {
        ch: '\u{1f3db}',
        name: "classical building",
    },
    Emoji {
        ch: '\u{1f3dc}',
        name: "desert",
    },
    Emoji {
        ch: '\u{1f3dd}',
        name: "desert island",
    },
    Emoji {
        ch: '\u{1f3de}',
        name: "national park",
    },
    Emoji {
        ch: '\u{1f3df}',
        name: "stadium",
    },
    Emoji {
        ch: '\u{1f3e0}',
        name: "house building",
    },
    Emoji {
        ch: '\u{1f3e1}',
        name: "house with garden",
    },
    Emoji {
        ch: '\u{1f3e2}',
        name: "office building",
    },
    Emoji {
        ch: '\u{1f3e3}',
        name: "japanese post office",
    },
    Emoji {
        ch: '\u{1f3e4}',
        name: "european post office",
    },
    Emoji {
        ch: '\u{1f3e5}',
        name: "hospital",
    },
    Emoji {
        ch: '\u{1f3e6}',
        name: "bank",
    },
    Emoji {
        ch: '\u{1f3e7}',
        name: "automated teller machine",
    },
    Emoji {
        ch: '\u{1f3e8}',
        name: "hotel",
    },
    Emoji {
        ch: '\u{1f3e9}',
        name: "love hotel",
    },
    Emoji {
        ch: '\u{1f3ea}',
        name: "convenience store",
    },
    Emoji {
        ch: '\u{1f3eb}',
        name: "school",
    },
    Emoji {
        ch: '\u{1f3ec}',
        name: "department store",
    },
    Emoji {
        ch: '\u{1f3ed}',
        name: "factory",
    },
    Emoji {
        ch: '\u{1f3ee}',
        name: "izakaya lantern",
    },
    Emoji {
        ch: '\u{1f3ef}',
        name: "japanese castle",
    },
    Emoji {
        ch: '\u{1f3f0}',
        name: "european castle",
    },
    Emoji {
        ch: '\u{1f3f3}',
        name: "white flag",
    },
    Emoji {
        ch: '\u{1f3f4}',
        name: "waving black flag",
    },
    Emoji {
        ch: '\u{1f3f5}',
        name: "rosette",
    },
    Emoji {
        ch: '\u{1f3f7}',
        name: "label",
    },
    Emoji {
        ch: '\u{1f3f8}',
        name: "badminton racquet and shuttlecock",
    },
    Emoji {
        ch: '\u{1f3f9}',
        name: "bow and arrow",
    },
    Emoji {
        ch: '\u{1f3fa}',
        name: "amphora",
    },
    Emoji {
        ch: '\u{1f3fb}',
        name: "emoji modifier fitzpatrick type-1-2",
    },
    Emoji {
        ch: '\u{1f3fc}',
        name: "emoji modifier fitzpatrick type-3",
    },
    Emoji {
        ch: '\u{1f3fd}',
        name: "emoji modifier fitzpatrick type-4",
    },
    Emoji {
        ch: '\u{1f3fe}',
        name: "emoji modifier fitzpatrick type-5",
    },
    Emoji {
        ch: '\u{1f3ff}',
        name: "emoji modifier fitzpatrick type-6",
    },
    Emoji {
        ch: '\u{1f400}',
        name: "rat",
    },
    Emoji {
        ch: '\u{1f401}',
        name: "mouse",
    },
    Emoji {
        ch: '\u{1f402}',
        name: "ox",
    },
    Emoji {
        ch: '\u{1f403}',
        name: "water buffalo",
    },
    Emoji {
        ch: '\u{1f404}',
        name: "cow",
    },
    Emoji {
        ch: '\u{1f405}',
        name: "tiger",
    },
    Emoji {
        ch: '\u{1f406}',
        name: "leopard",
    },
    Emoji {
        ch: '\u{1f407}',
        name: "rabbit",
    },
    Emoji {
        ch: '\u{1f408}',
        name: "cat",
    },
    Emoji {
        ch: '\u{1f409}',
        name: "dragon",
    },
    Emoji {
        ch: '\u{1f40a}',
        name: "crocodile",
    },
    Emoji {
        ch: '\u{1f40b}',
        name: "whale",
    },
    Emoji {
        ch: '\u{1f40c}',
        name: "snail",
    },
    Emoji {
        ch: '\u{1f40d}',
        name: "snake",
    },
    Emoji {
        ch: '\u{1f40e}',
        name: "horse",
    },
    Emoji {
        ch: '\u{1f40f}',
        name: "ram",
    },
    Emoji {
        ch: '\u{1f410}',
        name: "goat",
    },
    Emoji {
        ch: '\u{1f411}',
        name: "sheep",
    },
    Emoji {
        ch: '\u{1f412}',
        name: "monkey",
    },
    Emoji {
        ch: '\u{1f413}',
        name: "rooster",
    },
    Emoji {
        ch: '\u{1f414}',
        name: "chicken",
    },
    Emoji {
        ch: '\u{1f415}',
        name: "dog",
    },
    Emoji {
        ch: '\u{1f416}',
        name: "pig",
    },
    Emoji {
        ch: '\u{1f417}',
        name: "boar",
    },
    Emoji {
        ch: '\u{1f418}',
        name: "elephant",
    },
    Emoji {
        ch: '\u{1f419}',
        name: "octopus",
    },
    Emoji {
        ch: '\u{1f41a}',
        name: "spiral shell",
    },
    Emoji {
        ch: '\u{1f41b}',
        name: "bug",
    },
    Emoji {
        ch: '\u{1f41c}',
        name: "ant",
    },
    Emoji {
        ch: '\u{1f41d}',
        name: "honeybee",
    },
    Emoji {
        ch: '\u{1f41e}',
        name: "lady beetle",
    },
    Emoji {
        ch: '\u{1f41f}',
        name: "fish",
    },
    Emoji {
        ch: '\u{1f420}',
        name: "tropical fish",
    },
    Emoji {
        ch: '\u{1f421}',
        name: "blowfish",
    },
    Emoji {
        ch: '\u{1f422}',
        name: "turtle",
    },
    Emoji {
        ch: '\u{1f423}',
        name: "hatching chick",
    },
    Emoji {
        ch: '\u{1f424}',
        name: "baby chick",
    },
    Emoji {
        ch: '\u{1f425}',
        name: "front-facing baby chick",
    },
    Emoji {
        ch: '\u{1f426}',
        name: "bird",
    },
    Emoji {
        ch: '\u{1f427}',
        name: "penguin",
    },
    Emoji {
        ch: '\u{1f428}',
        name: "koala",
    },
    Emoji {
        ch: '\u{1f429}',
        name: "poodle",
    },
    Emoji {
        ch: '\u{1f42a}',
        name: "dromedary camel",
    },
    Emoji {
        ch: '\u{1f42b}',
        name: "bactrian camel",
    },
    Emoji {
        ch: '\u{1f42c}',
        name: "dolphin",
    },
    Emoji {
        ch: '\u{1f42d}',
        name: "mouse face",
    },
    Emoji {
        ch: '\u{1f42e}',
        name: "cow face",
    },
    Emoji {
        ch: '\u{1f42f}',
        name: "tiger face",
    },
    Emoji {
        ch: '\u{1f430}',
        name: "rabbit face",
    },
    Emoji {
        ch: '\u{1f431}',
        name: "cat face",
    },
    Emoji {
        ch: '\u{1f432}',
        name: "dragon face",
    },
    Emoji {
        ch: '\u{1f433}',
        name: "spouting whale",
    },
    Emoji {
        ch: '\u{1f434}',
        name: "horse face",
    },
    Emoji {
        ch: '\u{1f435}',
        name: "monkey face",
    },
    Emoji {
        ch: '\u{1f436}',
        name: "dog face",
    },
    Emoji {
        ch: '\u{1f437}',
        name: "pig face",
    },
    Emoji {
        ch: '\u{1f438}',
        name: "frog face",
    },
    Emoji {
        ch: '\u{1f439}',
        name: "hamster face",
    },
    Emoji {
        ch: '\u{1f43a}',
        name: "wolf face",
    },
    Emoji {
        ch: '\u{1f43b}',
        name: "bear face",
    },
    Emoji {
        ch: '\u{1f43c}',
        name: "panda face",
    },
    Emoji {
        ch: '\u{1f43d}',
        name: "pig nose",
    },
    Emoji {
        ch: '\u{1f43e}',
        name: "paw prints",
    },
    Emoji {
        ch: '\u{1f43f}',
        name: "chipmunk",
    },
    Emoji {
        ch: '\u{1f440}',
        name: "eyes",
    },
    Emoji {
        ch: '\u{1f441}',
        name: "eye",
    },
    Emoji {
        ch: '\u{1f442}',
        name: "ear",
    },
    Emoji {
        ch: '\u{1f443}',
        name: "nose",
    },
    Emoji {
        ch: '\u{1f444}',
        name: "mouth",
    },
    Emoji {
        ch: '\u{1f445}',
        name: "tongue",
    },
    Emoji {
        ch: '\u{1f446}',
        name: "white up pointing backhand index",
    },
    Emoji {
        ch: '\u{1f447}',
        name: "white down pointing backhand index",
    },
    Emoji {
        ch: '\u{1f448}',
        name: "white left pointing backhand index",
    },
    Emoji {
        ch: '\u{1f449}',
        name: "white right pointing backhand index",
    },
    Emoji {
        ch: '\u{1f44a}',
        name: "fisted hand sign",
    },
    Emoji {
        ch: '\u{1f450}',
        name: "open hands sign",
    },
    Emoji {
        ch: '\u{1f451}',
        name: "crown",
    },
    Emoji {
        ch: '\u{1f452}',
        name: "womans hat",
    },
    Emoji {
        ch: '\u{1f453}',
        name: "eyeglasses",
    },
    Emoji {
        ch: '\u{1f454}',
        name: "necktie",
    },
    Emoji {
        ch: '\u{1f455}',
        name: "t-shirt",
    },
    Emoji {
        ch: '\u{1f456}',
        name: "jeans",
    },
    Emoji {
        ch: '\u{1f457}',
        name: "dress",
    },
    Emoji {
        ch: '\u{1f458}',
        name: "kimono",
    },
    Emoji {
        ch: '\u{1f459}',
        name: "bikini",
    },
    Emoji {
        ch: '\u{1f45a}',
        name: "womans clothes",
    },
    Emoji {
        ch: '\u{1f45b}',
        name: "purse",
    },
    Emoji {
        ch: '\u{1f45c}',
        name: "handbag",
    },
    Emoji {
        ch: '\u{1f45d}',
        name: "pouch",
    },
    Emoji {
        ch: '\u{1f45e}',
        name: "mans shoe",
    },
    Emoji {
        ch: '\u{1f45f}',
        name: "athletic shoe",
    },
    Emoji {
        ch: '\u{1f460}',
        name: "high-heeled shoe",
    },
    Emoji {
        ch: '\u{1f461}',
        name: "womans sandal",
    },
    Emoji {
        ch: '\u{1f462}',
        name: "womans boots",
    },
    Emoji {
        ch: '\u{1f463}',
        name: "footprints",
    },
    Emoji {
        ch: '\u{1f464}',
        name: "bust in silhouette",
    },
    Emoji {
        ch: '\u{1f465}',
        name: "busts in silhouette",
    },
    Emoji {
        ch: '\u{1f466}',
        name: "boy",
    },
    Emoji {
        ch: '\u{1f467}',
        name: "girl",
    },
    Emoji {
        ch: '\u{1f468}',
        name: "man",
    },
    Emoji {
        ch: '\u{1f469}',
        name: "woman",
    },
    Emoji {
        ch: '\u{1f46a}',
        name: "family",
    },
    Emoji {
        ch: '\u{1f46b}',
        name: "man and woman holding hands",
    },
    Emoji {
        ch: '\u{1f46c}',
        name: "two men holding hands",
    },
    Emoji {
        ch: '\u{1f46d}',
        name: "two women holding hands",
    },
    Emoji {
        ch: '\u{1f46e}',
        name: "police officer",
    },
    Emoji {
        ch: '\u{1f46f}',
        name: "woman with bunny ears",
    },
    Emoji {
        ch: '\u{1f470}',
        name: "bride with veil",
    },
    Emoji {
        ch: '\u{1f471}',
        name: "person with blond hair",
    },
    Emoji {
        ch: '\u{1f472}',
        name: "man with gua pi mao",
    },
    Emoji {
        ch: '\u{1f473}',
        name: "man with turban",
    },
    Emoji {
        ch: '\u{1f474}',
        name: "older man",
    },
    Emoji {
        ch: '\u{1f475}',
        name: "older woman",
    },
    Emoji {
        ch: '\u{1f476}',
        name: "baby",
    },
    Emoji {
        ch: '\u{1f477}',
        name: "construction worker",
    },
    Emoji {
        ch: '\u{1f478}',
        name: "princess",
    },
    Emoji {
        ch: '\u{1f479}',
        name: "japanese ogre",
    },
    Emoji {
        ch: '\u{1f47a}',
        name: "japanese goblin",
    },
    Emoji {
        ch: '\u{1f47b}',
        name: "ghost",
    },
    Emoji {
        ch: '\u{1f47c}',
        name: "baby angel",
    },
    Emoji {
        ch: '\u{1f47d}',
        name: "extraterrestrial alien",
    },
    Emoji {
        ch: '\u{1f47e}',
        name: "alien monster",
    },
    Emoji {
        ch: '\u{1f47f}',
        name: "imp",
    },
    Emoji {
        ch: '\u{1f480}',
        name: "skull",
    },
    Emoji {
        ch: '\u{1f481}',
        name: "information desk person",
    },
    Emoji {
        ch: '\u{1f482}',
        name: "guardsman",
    },
    Emoji {
        ch: '\u{1f483}',
        name: "dancer",
    },
    Emoji {
        ch: '\u{1f484}',
        name: "lipstick",
    },
    Emoji {
        ch: '\u{1f485}',
        name: "nail polish",
    },
    Emoji {
        ch: '\u{1f486}',
        name: "face massage",
    },
    Emoji {
        ch: '\u{1f487}',
        name: "haircut",
    },
    Emoji {
        ch: '\u{1f488}',
        name: "barber pole",
    },
    Emoji {
        ch: '\u{1f489}',
        name: "syringe",
    },
    Emoji {
        ch: '\u{1f48a}',
        name: "pill",
    },
    Emoji {
        ch: '\u{1f48b}',
        name: "kiss mark",
    },
    Emoji {
        ch: '\u{1f48c}',
        name: "love letter",
    },
    Emoji {
        ch: '\u{1f48d}',
        name: "ring",
    },
    Emoji {
        ch: '\u{1f48e}',
        name: "gem stone",
    },
    Emoji {
        ch: '\u{1f48f}',
        name: "kiss",
    },
    Emoji {
        ch: '\u{1f490}',
        name: "bouquet",
    },
    Emoji {
        ch: '\u{1f491}',
        name: "couple with heart",
    },
    Emoji {
        ch: '\u{1f492}',
        name: "wedding",
    },
    Emoji {
        ch: '\u{1f493}',
        name: "beating heart",
    },
    Emoji {
        ch: '\u{1f494}',
        name: "broken heart",
    },
    Emoji {
        ch: '\u{1f495}',
        name: "two hearts",
    },
    Emoji {
        ch: '\u{1f496}',
        name: "sparkling heart",
    },
    Emoji {
        ch: '\u{1f497}',
        name: "growing heart",
    },
    Emoji {
        ch: '\u{1f498}',
        name: "heart with arrow",
    },
    Emoji {
        ch: '\u{1f499}',
        name: "blue heart",
    },
    Emoji {
        ch: '\u{1f49a}',
        name: "green heart",
    },
    Emoji {
        ch: '\u{1f49b}',
        name: "yellow heart",
    },
    Emoji {
        ch: '\u{1f49c}',
        name: "purple heart",
    },
    Emoji {
        ch: '\u{1f49d}',
        name: "heart with ribbon",
    },
    Emoji {
        ch: '\u{1f49e}',
        name: "revolving hearts",
    },
    Emoji {
        ch: '\u{1f49f}',
        name: "heart decoration",
    },
    Emoji {
        ch: '\u{1f4a0}',
        name: "diamond shape with a dot inside",
    },
    Emoji {
        ch: '\u{1f4a1}',
        name: "electric light bulb",
    },
    Emoji {
        ch: '\u{1f4a2}',
        name: "anger symbol",
    },
    Emoji {
        ch: '\u{1f4a3}',
        name: "bomb",
    },
    Emoji {
        ch: '\u{1f4a4}',
        name: "sleeping symbol",
    },
    Emoji {
        ch: '\u{1f4a5}',
        name: "collision symbol",
    },
    Emoji {
        ch: '\u{1f4a6}',
        name: "splashing sweat symbol",
    },
    Emoji {
        ch: '\u{1f4a7}',
        name: "droplet",
    },
    Emoji {
        ch: '\u{1f4a8}',
        name: "dash symbol",
    },
    Emoji {
        ch: '\u{1f4a9}',
        name: "pile of poo",
    },
    Emoji {
        ch: '\u{1f4ab}',
        name: "dizzy symbol",
    },
    Emoji {
        ch: '\u{1f4ac}',
        name: "speech balloon",
    },
    Emoji {
        ch: '\u{1f4ad}',
        name: "thought balloon",
    },
    Emoji {
        ch: '\u{1f4ae}',
        name: "white flower",
    },
    Emoji {
        ch: '\u{1f4b0}',
        name: "money bag",
    },
    Emoji {
        ch: '\u{1f4b1}',
        name: "currency exchange",
    },
    Emoji {
        ch: '\u{1f4b2}',
        name: "heavy dollar sign",
    },
    Emoji {
        ch: '\u{1f4b3}',
        name: "credit card",
    },
    Emoji {
        ch: '\u{1f4b4}',
        name: "banknote with yen sign",
    },
    Emoji {
        ch: '\u{1f4b5}',
        name: "banknote with dollar sign",
    },
    Emoji {
        ch: '\u{1f4b6}',
        name: "banknote with euro sign",
    },
    Emoji {
        ch: '\u{1f4b7}',
        name: "banknote with pound sign",
    },
    Emoji {
        ch: '\u{1f4b8}',
        name: "money with wings",
    },
    Emoji {
        ch: '\u{1f4b9}',
        name: "chart with upwards trend and yen sign",
    },
    Emoji {
        ch: '\u{1f4ba}',
        name: "seat",
    },
    Emoji {
        ch: '\u{1f4bb}',
        name: "personal computer",
    },
    Emoji {
        ch: '\u{1f4bc}',
        name: "briefcase",
    },
    Emoji {
        ch: '\u{1f4bd}',
        name: "minidisc",
    },
    Emoji {
        ch: '\u{1f4be}',
        name: "floppy disk",
    },
    Emoji {
        ch: '\u{1f4bf}',
        name: "optical disc",
    },
    Emoji {
        ch: '\u{1f4c0}',
        name: "dvd",
    },
    Emoji {
        ch: '\u{1f4c1}',
        name: "file folder",
    },
    Emoji {
        ch: '\u{1f4c2}',
        name: "open file folder",
    },
    Emoji {
        ch: '\u{1f4c3}',
        name: "page with curl",
    },
    Emoji {
        ch: '\u{1f4c4}',
        name: "page facing up",
    },
    Emoji {
        ch: '\u{1f4c5}',
        name: "calendar",
    },
    Emoji {
        ch: '\u{1f4c6}',
        name: "tear-off calendar",
    },
    Emoji {
        ch: '\u{1f4c7}',
        name: "card index",
    },
    Emoji {
        ch: '\u{1f4c8}',
        name: "chart with upwards trend",
    },
    Emoji {
        ch: '\u{1f4c9}',
        name: "chart with downwards trend",
    },
    Emoji {
        ch: '\u{1f4ca}',
        name: "bar chart",
    },
    Emoji {
        ch: '\u{1f4cb}',
        name: "clipboard",
    },
    Emoji {
        ch: '\u{1f4cc}',
        name: "pushpin",
    },
    Emoji {
        ch: '\u{1f4cd}',
        name: "round pushpin",
    },
    Emoji {
        ch: '\u{1f4ce}',
        name: "paperclip",
    },
    Emoji {
        ch: '\u{1f4cf}',
        name: "straight ruler",
    },
    Emoji {
        ch: '\u{1f4d0}',
        name: "triangular ruler",
    },
    Emoji {
        ch: '\u{1f4d1}',
        name: "bookmark tabs",
    },
    Emoji {
        ch: '\u{1f4d2}',
        name: "ledger",
    },
    Emoji {
        ch: '\u{1f4d3}',
        name: "notebook",
    },
    Emoji {
        ch: '\u{1f4d4}',
        name: "notebook with decorative cover",
    },
    Emoji {
        ch: '\u{1f4d5}',
        name: "closed book",
    },
    Emoji {
        ch: '\u{1f4d6}',
        name: "open book",
    },
    Emoji {
        ch: '\u{1f4d7}',
        name: "green book",
    },
    Emoji {
        ch: '\u{1f4d8}',
        name: "blue book",
    },
    Emoji {
        ch: '\u{1f4d9}',
        name: "orange book",
    },
    Emoji {
        ch: '\u{1f4da}',
        name: "books",
    },
    Emoji {
        ch: '\u{1f4db}',
        name: "name badge",
    },
    Emoji {
        ch: '\u{1f4dc}',
        name: "scroll",
    },
    Emoji {
        ch: '\u{1f4dd}',
        name: "memo",
    },
    Emoji {
        ch: '\u{1f4de}',
        name: "telephone receiver",
    },
    Emoji {
        ch: '\u{1f4df}',
        name: "pager",
    },
    Emoji {
        ch: '\u{1f4e0}',
        name: "fax machine",
    },
    Emoji {
        ch: '\u{1f4e1}',
        name: "satellite antenna",
    },
    Emoji {
        ch: '\u{1f4e2}',
        name: "public address loudspeaker",
    },
    Emoji {
        ch: '\u{1f4e3}',
        name: "cheering megaphone",
    },
    Emoji {
        ch: '\u{1f4e4}',
        name: "outbox tray",
    },
    Emoji {
        ch: '\u{1f4e5}',
        name: "inbox tray",
    },
    Emoji {
        ch: '\u{1f4e6}',
        name: "package",
    },
    Emoji {
        ch: '\u{1f4e7}',
        name: "e-mail symbol",
    },
    Emoji {
        ch: '\u{1f4e8}',
        name: "incoming envelope",
    },
    Emoji {
        ch: '\u{1f4e9}',
        name: "envelope with downwards arrow above",
    },
    Emoji {
        ch: '\u{1f4ea}',
        name: "closed mailbox with lowered flag",
    },
    Emoji {
        ch: '\u{1f4eb}',
        name: "closed mailbox with raised flag",
    },
    Emoji {
        ch: '\u{1f4ec}',
        name: "open mailbox with raised flag",
    },
    Emoji {
        ch: '\u{1f4ed}',
        name: "open mailbox with lowered flag",
    },
    Emoji {
        ch: '\u{1f4ee}',
        name: "postbox",
    },
    Emoji {
        ch: '\u{1f4ef}',
        name: "postal horn",
    },
    Emoji {
        ch: '\u{1f4f0}',
        name: "newspaper",
    },
    Emoji {
        ch: '\u{1f4f1}',
        name: "mobile phone",
    },
    Emoji {
        ch: '\u{1f4f2}',
        name: "mobile phone with rightwards arrow at left",
    },
    Emoji {
        ch: '\u{1f4f3}',
        name: "vibration mode",
    },
    Emoji {
        ch: '\u{1f4f4}',
        name: "mobile phone off",
    },
    Emoji {
        ch: '\u{1f4f5}',
        name: "no mobile phones",
    },
    Emoji {
        ch: '\u{1f4f6}',
        name: "antenna with bars",
    },
    Emoji {
        ch: '\u{1f4f7}',
        name: "camera",
    },
    Emoji {
        ch: '\u{1f4f8}',
        name: "camera with flash",
    },
    Emoji {
        ch: '\u{1f4f9}',
        name: "video camera",
    },
    Emoji {
        ch: '\u{1f4fa}',
        name: "television",
    },
    Emoji {
        ch: '\u{1f4fb}',
        name: "radio",
    },
    Emoji {
        ch: '\u{1f4fc}',
        name: "videocassette",
    },
    Emoji {
        ch: '\u{1f4fd}',
        name: "film projector",
    },
    Emoji {
        ch: '\u{1f4ff}',
        name: "prayer beads",
    },
    Emoji {
        ch: '\u{1f500}',
        name: "twisted rightwards arrows",
    },
    Emoji {
        ch: '\u{1f501}',
        name: "clockwise rightwards and leftwards open circle arrows",
    },
    Emoji {
        ch: '\u{1f502}',
        name: "clockwise rightwards and leftwards open circle arrows with circled one overlay",
    },
    Emoji {
        ch: '\u{1f503}',
        name: "clockwise downwards and upwards open circle arrows",
    },
    Emoji {
        ch: '\u{1f504}',
        name: "anticlockwise downwards and upwards open circle arrows",
    },
    Emoji {
        ch: '\u{1f505}',
        name: "low brightness symbol",
    },
    Emoji {
        ch: '\u{1f506}',
        name: "high brightness symbol",
    },
    Emoji {
        ch: '\u{1f507}',
        name: "speaker with cancellation stroke",
    },
    Emoji {
        ch: '\u{1f508}',
        name: "speaker",
    },
    Emoji {
        ch: '\u{1f509}',
        name: "speaker with one sound wave",
    },
    Emoji {
        ch: '\u{1f50a}',
        name: "speaker with three sound waves",
    },
    Emoji {
        ch: '\u{1f50b}',
        name: "battery",
    },
    Emoji {
        ch: '\u{1f50c}',
        name: "electric plug",
    },
    Emoji {
        ch: '\u{1f50d}',
        name: "left-pointing magnifying glass",
    },
    Emoji {
        ch: '\u{1f50e}',
        name: "right-pointing magnifying glass",
    },
    Emoji {
        ch: '\u{1f50f}',
        name: "lock with ink pen",
    },
    Emoji {
        ch: '\u{1f510}',
        name: "closed lock with key",
    },
    Emoji {
        ch: '\u{1f511}',
        name: "key",
    },
    Emoji {
        ch: '\u{1f512}',
        name: "lock",
    },
    Emoji {
        ch: '\u{1f513}',
        name: "open lock",
    },
    Emoji {
        ch: '\u{1f514}',
        name: "bell",
    },
    Emoji {
        ch: '\u{1f515}',
        name: "bell with cancellation stroke",
    },
    Emoji {
        ch: '\u{1f516}',
        name: "bookmark",
    },
    Emoji {
        ch: '\u{1f517}',
        name: "link symbol",
    },
    Emoji {
        ch: '\u{1f518}',
        name: "radio button",
    },
    Emoji {
        ch: '\u{1f519}',
        name: "back with leftwards arrow above",
    },
    Emoji {
        ch: '\u{1f51a}',
        name: "end with leftwards arrow above",
    },
    Emoji {
        ch: '\u{1f51b}',
        name: "on with exclamation mark with left right arrow above",
    },
    Emoji {
        ch: '\u{1f51c}',
        name: "soon with rightwards arrow above",
    },
    Emoji {
        ch: '\u{1f51d}',
        name: "top with upwards arrow above",
    },
    Emoji {
        ch: '\u{1f51e}',
        name: "no one under eighteen symbol",
    },
    Emoji {
        ch: '\u{1f51f}',
        name: "keycap ten",
    },
    Emoji {
        ch: '\u{1f520}',
        name: "input symbol for latin capital letters",
    },
    Emoji {
        ch: '\u{1f521}',
        name: "input symbol for latin small letters",
    },
    Emoji {
        ch: '\u{1f522}',
        name: "input symbol for numbers",
    },
    Emoji {
        ch: '\u{1f523}',
        name: "input symbol for symbols",
    },
    Emoji {
        ch: '\u{1f524}',
        name: "input symbol for latin letters",
    },
    Emoji {
        ch: '\u{1f526}',
        name: "electric torch",
    },
    Emoji {
        ch: '\u{1f527}',
        name: "wrench",
    },
    Emoji {
        ch: '\u{1f528}',
        name: "hammer",
    },
    Emoji {
        ch: '\u{1f529}',
        name: "nut and bolt",
    },
    Emoji {
        ch: '\u{1f52a}',
        name: "hocho",
    },
    Emoji {
        ch: '\u{1f52b}',
        name: "pistol",
    },
    Emoji {
        ch: '\u{1f52c}',
        name: "microscope",
    },
    Emoji {
        ch: '\u{1f52d}',
        name: "telescope",
    },
    Emoji {
        ch: '\u{1f52e}',
        name: "crystal ball",
    },
    Emoji {
        ch: '\u{1f52f}',
        name: "six pointed star with middle dot",
    },
    Emoji {
        ch: '\u{1f530}',
        name: "japanese symbol for beginner",
    },
    Emoji {
        ch: '\u{1f531}',
        name: "trident emblem",
    },
    Emoji {
        ch: '\u{1f532}',
        name: "black square button",
    },
    Emoji {
        ch: '\u{1f533}',
        name: "white square button",
    },
    Emoji {
        ch: '\u{1f534}',
        name: "large red circle",
    },
    Emoji {
        ch: '\u{1f535}',
        name: "large blue circle",
    },
    Emoji {
        ch: '\u{1f536}',
        name: "large orange diamond",
    },
    Emoji {
        ch: '\u{1f537}',
        name: "large blue diamond",
    },
    Emoji {
        ch: '\u{1f538}',
        name: "small orange diamond",
    },
    Emoji {
        ch: '\u{1f539}',
        name: "small blue diamond",
    },
    Emoji {
        ch: '\u{1f53a}',
        name: "up-pointing red triangle",
    },
    Emoji {
        ch: '\u{1f53b}',
        name: "down-pointing red triangle",
    },
    Emoji {
        ch: '\u{1f53c}',
        name: "up-pointing small red triangle",
    },
    Emoji {
        ch: '\u{1f53d}',
        name: "down-pointing small red triangle",
    },
    Emoji {
        ch: '\u{1f549}',
        name: "om",
    },
    Emoji {
        ch: '\u{1f54a}',
        name: "dove",
    },
    Emoji {
        ch: '\u{1f54b}',
        name: "kaaba",
    },
    Emoji {
        ch: '\u{1f54c}',
        name: "mosque",
    },
    Emoji {
        ch: '\u{1f54d}',
        name: "synagogue",
    },
    Emoji {
        ch: '\u{1f54e}',
        name: "menorah with nine branches",
    },
    Emoji {
        ch: '\u{1f550}',
        name: "clock face one oclock",
    },
    Emoji {
        ch: '\u{1f551}',
        name: "clock face two oclock",
    },
    Emoji {
        ch: '\u{1f552}',
        name: "clock face three oclock",
    },
    Emoji {
        ch: '\u{1f553}',
        name: "clock face four oclock",
    },
    Emoji {
        ch: '\u{1f554}',
        name: "clock face five oclock",
    },
    Emoji {
        ch: '\u{1f555}',
        name: "clock face six oclock",
    },
    Emoji {
        ch: '\u{1f556}',
        name: "clock face seven oclock",
    },
    Emoji {
        ch: '\u{1f557}',
        name: "clock face eight oclock",
    },
    Emoji {
        ch: '\u{1f558}',
        name: "clock face nine oclock",
    },
    Emoji {
        ch: '\u{1f559}',
        name: "clock face ten oclock",
    },
    Emoji {
        ch: '\u{1f55a}',
        name: "clock face eleven oclock",
    },
    Emoji {
        ch: '\u{1f55b}',
        name: "clock face twelve oclock",
    },
    Emoji {
        ch: '\u{1f55c}',
        name: "clock face one-thirty",
    },
    Emoji {
        ch: '\u{1f55d}',
        name: "clock face two-thirty",
    },
    Emoji {
        ch: '\u{1f55e}',
        name: "clock face three-thirty",
    },
    Emoji {
        ch: '\u{1f55f}',
        name: "clock face four-thirty",
    },
    Emoji {
        ch: '\u{1f560}',
        name: "clock face five-thirty",
    },
    Emoji {
        ch: '\u{1f561}',
        name: "clock face six-thirty",
    },
    Emoji {
        ch: '\u{1f562}',
        name: "clock face seven-thirty",
    },
    Emoji {
        ch: '\u{1f563}',
        name: "clock face eight-thirty",
    },
    Emoji {
        ch: '\u{1f564}',
        name: "clock face nine-thirty",
    },
    Emoji {
        ch: '\u{1f565}',
        name: "clock face ten-thirty",
    },
    Emoji {
        ch: '\u{1f566}',
        name: "clock face eleven-thirty",
    },
    Emoji {
        ch: '\u{1f567}',
        name: "clock face twelve-thirty",
    },
    Emoji {
        ch: '\u{1f56f}',
        name: "candle",
    },
    Emoji {
        ch: '\u{1f570}',
        name: "mantelpiece clock",
    },
    Emoji {
        ch: '\u{1f573}',
        name: "hole",
    },
    Emoji {
        ch: '\u{1f574}',
        name: "person in suit levitating",
    },
    Emoji {
        ch: '\u{1f575}',
        name: "detective",
    },
    Emoji {
        ch: '\u{1f576}',
        name: "sunglasses",
    },
    Emoji {
        ch: '\u{1f577}',
        name: "spider",
    },
    Emoji {
        ch: '\u{1f578}',
        name: "spider web",
    },
    Emoji {
        ch: '\u{1f579}',
        name: "joystick",
    },
    Emoji {
        ch: '\u{1f57a}',
        name: "man dancing",
    },
    Emoji {
        ch: '\u{1f587}',
        name: "linked paperclips",
    },
    Emoji {
        ch: '\u{1f58a}',
        name: "pen",
    },
    Emoji {
        ch: '\u{1f58b}',
        name: "fountain pen",
    },
    Emoji {
        ch: '\u{1f58c}',
        name: "paintbrush",
    },
    Emoji {
        ch: '\u{1f58d}',
        name: "crayon",
    },
    Emoji {
        ch: '\u{1f590}',
        name: "hand with fingers splayed",
    },
    Emoji {
        ch: '\u{1f595}',
        name: "reversed hand with middle finger extended",
    },
    Emoji {
        ch: '\u{1f596}',
        name: "raised hand with part between middle and ring fingers",
    },
    Emoji {
        ch: '\u{1f5a4}',
        name: "black heart",
    },
    Emoji {
        ch: '\u{1f5a5}',
        name: "desktop computer",
    },
    Emoji {
        ch: '\u{1f5a8}',
        name: "printer",
    },
    Emoji {
        ch: '\u{1f5b1}',
        name: "computer mouse",
    },
    Emoji {
        ch: '\u{1f5b2}',
        name: "trackball",
    },
    Emoji {
        ch: '\u{1f5bc}',
        name: "framed picture",
    },
    Emoji {
        ch: '\u{1f5c2}',
        name: "card index dividers",
    },
    Emoji {
        ch: '\u{1f5c3}',
        name: "card file box",
    },
    Emoji {
        ch: '\u{1f5c4}',
        name: "file cabinet",
    },
    Emoji {
        ch: '\u{1f5d1}',
        name: "wastebasket",
    },
    Emoji {
        ch: '\u{1f5d2}',
        name: "spiral notepad",
    },
    Emoji {
        ch: '\u{1f5d3}',
        name: "spiral calendar",
    },
    Emoji {
        ch: '\u{1f5dc}',
        name: "clamp",
    },
    Emoji {
        ch: '\u{1f5dd}',
        name: "old key",
    },
    Emoji {
        ch: '\u{1f5de}',
        name: "rolled-up newspaper",
    },
    Emoji {
        ch: '\u{1f5e1}',
        name: "dagger",
    },
    Emoji {
        ch: '\u{1f5e3}',
        name: "speaking head",
    },
    Emoji {
        ch: '\u{1f5e8}',
        name: "left speech bubble",
    },
    Emoji {
        ch: '\u{1f5ef}',
        name: "right anger bubble",
    },
    Emoji {
        ch: '\u{1f5f3}',
        name: "ballot box with ballot",
    },
    Emoji {
        ch: '\u{1f5fa}',
        name: "world map",
    },
    Emoji {
        ch: '\u{1f5fb}',
        name: "mount fuji",
    },
    Emoji {
        ch: '\u{1f5fc}',
        name: "tokyo tower",
    },
    Emoji {
        ch: '\u{1f5fd}',
        name: "statue of liberty",
    },
    Emoji {
        ch: '\u{1f5fe}',
        name: "silhouette of japan",
    },
    Emoji {
        ch: '\u{1f5ff}',
        name: "moyai",
    },
    Emoji {
        ch: '\u{1f601}',
        name: "grinning face with smiling eyes",
    },
    Emoji {
        ch: '\u{1f603}',
        name: "smiling face with open mouth",
    },
    Emoji {
        ch: '\u{1f604}',
        name: "smiling face with open mouth and smiling eyes",
    },
    Emoji {
        ch: '\u{1f606}',
        name: "smiling face with open mouth and tightly-closed eyes",
    },
    Emoji {
        ch: '\u{1f607}',
        name: "smiling face with halo",
    },
    Emoji {
        ch: '\u{1f608}',
        name: "smiling face with horns",
    },
    Emoji {
        ch: '\u{1f60b}',
        name: "face savouring delicious food",
    },
    Emoji {
        ch: '\u{1f60c}',
        name: "relieved face",
    },
    Emoji {
        ch: '\u{1f60f}',
        name: "smirking face",
    },
    Emoji {
        ch: '\u{1f610}',
        name: "neutral face",
    },
    Emoji {
        ch: '\u{1f611}',
        name: "expressionless face",
    },
    Emoji {
        ch: '\u{1f612}',
        name: "unamused face",
    },
    Emoji {
        ch: '\u{1f613}',
        name: "face with cold sweat",
    },
    Emoji {
        ch: '\u{1f614}',
        name: "pensive face",
    },
    Emoji {
        ch: '\u{1f615}',
        name: "confused face",
    },
    Emoji {
        ch: '\u{1f616}',
        name: "confounded face",
    },
    Emoji {
        ch: '\u{1f617}',
        name: "kissing face",
    },
    Emoji {
        ch: '\u{1f619}',
        name: "kissing face with smiling eyes",
    },
    Emoji {
        ch: '\u{1f61a}',
        name: "kissing face with closed eyes",
    },
    Emoji {
        ch: '\u{1f61b}',
        name: "face with stuck-out tongue",
    },
    Emoji {
        ch: '\u{1f61c}',
        name: "face with stuck-out tongue and winking eye",
    },
    Emoji {
        ch: '\u{1f61d}',
        name: "face with stuck-out tongue and tightly-closed eyes",
    },
    Emoji {
        ch: '\u{1f61e}',
        name: "disappointed face",
    },
    Emoji {
        ch: '\u{1f61f}',
        name: "worried face",
    },
    Emoji {
        ch: '\u{1f620}',
        name: "angry face",
    },
    Emoji {
        ch: '\u{1f623}',
        name: "persevering face",
    },
    Emoji {
        ch: '\u{1f624}',
        name: "face with look of triumph",
    },
    Emoji {
        ch: '\u{1f625}',
        name: "disappointed but relieved face",
    },
    Emoji {
        ch: '\u{1f626}',
        name: "frowning face with open mouth",
    },
    Emoji {
        ch: '\u{1f627}',
        name: "anguished face",
    },
    Emoji {
        ch: '\u{1f628}',
        name: "fearful face",
    },
    Emoji {
        ch: '\u{1f629}',
        name: "weary face",
    },
    Emoji {
        ch: '\u{1f62a}',
        name: "sleepy face",
    },
    Emoji {
        ch: '\u{1f62b}',
        name: "tired face",
    },
    Emoji {
        ch: '\u{1f62c}',
        name: "grimacing face",
    },
    Emoji {
        ch: '\u{1f62d}',
        name: "loudly crying face",
    },
    Emoji {
        ch: '\u{1f62e}',
        name: "face with open mouth",
    },
    Emoji {
        ch: '\u{1f62f}',
        name: "hushed face",
    },
    Emoji {
        ch: '\u{1f630}',
        name: "face with open mouth and cold sweat",
    },
    Emoji {
        ch: '\u{1f631}',
        name: "face screaming in fear",
    },
    Emoji {
        ch: '\u{1f632}',
        name: "astonished face",
    },
    Emoji {
        ch: '\u{1f633}',
        name: "flushed face",
    },
    Emoji {
        ch: '\u{1f635}',
        name: "dizzy face",
    },
    Emoji {
        ch: '\u{1f636}',
        name: "face without mouth",
    },
    Emoji {
        ch: '\u{1f637}',
        name: "face with medical mask",
    },
    Emoji {
        ch: '\u{1f638}',
        name: "grinning cat face with smiling eyes",
    },
    Emoji {
        ch: '\u{1f639}',
        name: "cat face with tears of joy",
    },
    Emoji {
        ch: '\u{1f63a}',
        name: "smiling cat face with open mouth",
    },
    Emoji {
        ch: '\u{1f63b}',
        name: "smiling cat face with heart-shaped eyes",
    },
    Emoji {
        ch: '\u{1f63c}',
        name: "cat face with wry smile",
    },
    Emoji {
        ch: '\u{1f63d}',
        name: "kissing cat face with closed eyes",
    },
    Emoji {
        ch: '\u{1f63e}',
        name: "pouting cat face",
    },
    Emoji {
        ch: '\u{1f63f}',
        name: "crying cat face",
    },
    Emoji {
        ch: '\u{1f640}',
        name: "weary cat face",
    },
    Emoji {
        ch: '\u{1f641}',
        name: "slightly frowning face",
    },
    Emoji {
        ch: '\u{1f642}',
        name: "slightly smiling face",
    },
    Emoji {
        ch: '\u{1f643}',
        name: "upside-down face",
    },
    Emoji {
        ch: '\u{1f644}',
        name: "face with rolling eyes",
    },
    Emoji {
        ch: '\u{1f645}',
        name: "face with no good gesture",
    },
    Emoji {
        ch: '\u{1f646}',
        name: "face with ok gesture",
    },
    Emoji {
        ch: '\u{1f647}',
        name: "person bowing deeply",
    },
    Emoji {
        ch: '\u{1f648}',
        name: "see-no-evil monkey",
    },
    Emoji {
        ch: '\u{1f649}',
        name: "hear-no-evil monkey",
    },
    Emoji {
        ch: '\u{1f64a}',
        name: "speak-no-evil monkey",
    },
    Emoji {
        ch: '\u{1f64b}',
        name: "happy person raising one hand",
    },
    Emoji {
        ch: '\u{1f64c}',
        name: "person raising both hands in celebration",
    },
    Emoji {
        ch: '\u{1f64d}',
        name: "person frowning",
    },
    Emoji {
        ch: '\u{1f64e}',
        name: "person with pouting face",
    },
    Emoji {
        ch: '\u{1f681}',
        name: "helicopter",
    },
    Emoji {
        ch: '\u{1f682}',
        name: "steam locomotive",
    },
    Emoji {
        ch: '\u{1f683}',
        name: "railway car",
    },
    Emoji {
        ch: '\u{1f684}',
        name: "high-speed train",
    },
    Emoji {
        ch: '\u{1f685}',
        name: "high-speed train with bullet nose",
    },
    Emoji {
        ch: '\u{1f686}',
        name: "train",
    },
    Emoji {
        ch: '\u{1f687}',
        name: "metro",
    },
    Emoji {
        ch: '\u{1f688}',
        name: "light rail",
    },
    Emoji {
        ch: '\u{1f689}',
        name: "station",
    },
    Emoji {
        ch: '\u{1f68a}',
        name: "tram",
    },
    Emoji {
        ch: '\u{1f68b}',
        name: "tram car",
    },
    Emoji {
        ch: '\u{1f68c}',
        name: "bus",
    },
    Emoji {
        ch: '\u{1f68d}',
        name: "oncoming bus",
    },
    Emoji {
        ch: '\u{1f68e}',
        name: "trolleybus",
    },
    Emoji {
        ch: '\u{1f68f}',
        name: "bus stop",
    },
    Emoji {
        ch: '\u{1f690}',
        name: "minibus",
    },
    Emoji {
        ch: '\u{1f691}',
        name: "ambulance",
    },
    Emoji {
        ch: '\u{1f692}',
        name: "fire engine",
    },
    Emoji {
        ch: '\u{1f693}',
        name: "police car",
    },
    Emoji {
        ch: '\u{1f694}',
        name: "oncoming police car",
    },
    Emoji {
        ch: '\u{1f695}',
        name: "taxi",
    },
    Emoji {
        ch: '\u{1f696}',
        name: "oncoming taxi",
    },
    Emoji {
        ch: '\u{1f697}',
        name: "automobile",
    },
    Emoji {
        ch: '\u{1f698}',
        name: "oncoming automobile",
    },
    Emoji {
        ch: '\u{1f699}',
        name: "recreational vehicle",
    },
    Emoji {
        ch: '\u{1f69a}',
        name: "delivery truck",
    },
    Emoji {
        ch: '\u{1f69b}',
        name: "articulated lorry",
    },
    Emoji {
        ch: '\u{1f69c}',
        name: "tractor",
    },
    Emoji {
        ch: '\u{1f69d}',
        name: "monorail",
    },
    Emoji {
        ch: '\u{1f69e}',
        name: "mountain railway",
    },
    Emoji {
        ch: '\u{1f69f}',
        name: "suspension railway",
    },
    Emoji {
        ch: '\u{1f6a0}',
        name: "mountain cableway",
    },
    Emoji {
        ch: '\u{1f6a1}',
        name: "aerial tramway",
    },
    Emoji {
        ch: '\u{1f6a2}',
        name: "ship",
    },
    Emoji {
        ch: '\u{1f6a3}',
        name: "rowboat",
    },
    Emoji {
        ch: '\u{1f6a4}',
        name: "speedboat",
    },
    Emoji {
        ch: '\u{1f6a5}',
        name: "horizontal traffic light",
    },
    Emoji {
        ch: '\u{1f6a6}',
        name: "vertical traffic light",
    },
    Emoji {
        ch: '\u{1f6a7}',
        name: "construction sign",
    },
    Emoji {
        ch: '\u{1f6a8}',
        name: "police cars revolving light",
    },
    Emoji {
        ch: '\u{1f6a9}',
        name: "triangular flag on post",
    },
    Emoji {
        ch: '\u{1f6aa}',
        name: "door",
    },
    Emoji {
        ch: '\u{1f6ab}',
        name: "no entry sign",
    },
    Emoji {
        ch: '\u{1f6ac}',
        name: "smoking symbol",
    },
    Emoji {
        ch: '\u{1f6ad}',
        name: "no smoking symbol",
    },
    Emoji {
        ch: '\u{1f6ae}',
        name: "put litter in its place symbol",
    },
    Emoji {
        ch: '\u{1f6af}',
        name: "do not litter symbol",
    },
    Emoji {
        ch: '\u{1f6b0}',
        name: "potable water symbol",
    },
    Emoji {
        ch: '\u{1f6b1}',
        name: "non-potable water symbol",
    },
    Emoji {
        ch: '\u{1f6b2}',
        name: "bicycle",
    },
    Emoji {
        ch: '\u{1f6b3}',
        name: "no bicycles",
    },
    Emoji {
        ch: '\u{1f6b4}',
        name: "bicyclist",
    },
    Emoji {
        ch: '\u{1f6b5}',
        name: "mountain bicyclist",
    },
    Emoji {
        ch: '\u{1f6b6}',
        name: "pedestrian",
    },
    Emoji {
        ch: '\u{1f6b7}',
        name: "no pedestrians",
    },
    Emoji {
        ch: '\u{1f6b8}',
        name: "children crossing",
    },
    Emoji {
        ch: '\u{1f6b9}',
        name: "mens symbol",
    },
    Emoji {
        ch: '\u{1f6ba}',
        name: "womens symbol",
    },
    Emoji {
        ch: '\u{1f6bb}',
        name: "restroom",
    },
    Emoji {
        ch: '\u{1f6bc}',
        name: "baby symbol",
    },
    Emoji {
        ch: '\u{1f6bd}',
        name: "toilet",
    },
    Emoji {
        ch: '\u{1f6be}',
        name: "water closet",
    },
    Emoji {
        ch: '\u{1f6bf}',
        name: "shower",
    },
    Emoji {
        ch: '\u{1f6c0}',
        name: "bath",
    },
    Emoji {
        ch: '\u{1f6c1}',
        name: "bathtub",
    },
    Emoji {
        ch: '\u{1f6c2}',
        name: "passport control",
    },
    Emoji {
        ch: '\u{1f6c3}',
        name: "customs",
    },
    Emoji {
        ch: '\u{1f6c4}',
        name: "baggage claim",
    },
    Emoji {
        ch: '\u{1f6c5}',
        name: "left luggage",
    },
    Emoji {
        ch: '\u{1f6cb}',
        name: "couch and lamp",
    },
    Emoji {
        ch: '\u{1f6cc}',
        name: "sleeping accommodation",
    },
    Emoji {
        ch: '\u{1f6cd}',
        name: "shopping bags",
    },
    Emoji {
        ch: '\u{1f6ce}',
        name: "bellhop bell",
    },
    Emoji {
        ch: '\u{1f6cf}',
        name: "bed",
    },
    Emoji {
        ch: '\u{1f6d0}',
        name: "place of worship",
    },
    Emoji {
        ch: '\u{1f6d1}',
        name: "octagonal sign",
    },
    Emoji {
        ch: '\u{1f6d2}',
        name: "shopping trolley",
    },
    Emoji {
        ch: '\u{1f6d5}',
        name: "hindu temple",
    },
    Emoji {
        ch: '\u{1f6d6}',
        name: "hut",
    },
    Emoji {
        ch: '\u{1f6d7}',
        name: "elevator",
    },
    Emoji {
        ch: '\u{1f6d8}',
        name: "landslide",
    },
    Emoji {
        ch: '\u{1f6dc}',
        name: "wireless",
    },
    Emoji {
        ch: '\u{1f6dd}',
        name: "playground slide",
    },
    Emoji {
        ch: '\u{1f6de}',
        name: "wheel",
    },
    Emoji {
        ch: '\u{1f6df}',
        name: "ring buoy",
    },
    Emoji {
        ch: '\u{1f6e0}',
        name: "hammer and wrench",
    },
    Emoji {
        ch: '\u{1f6e1}',
        name: "shield",
    },
    Emoji {
        ch: '\u{1f6e2}',
        name: "oil drum",
    },
    Emoji {
        ch: '\u{1f6e3}',
        name: "motorway",
    },
    Emoji {
        ch: '\u{1f6e4}',
        name: "railway track",
    },
    Emoji {
        ch: '\u{1f6e5}',
        name: "motor boat",
    },
    Emoji {
        ch: '\u{1f6e9}',
        name: "small airplane",
    },
    Emoji {
        ch: '\u{1f6eb}',
        name: "airplane departure",
    },
    Emoji {
        ch: '\u{1f6ec}',
        name: "airplane arriving",
    },
    Emoji {
        ch: '\u{1f6f0}',
        name: "satellite",
    },
    Emoji {
        ch: '\u{1f6f3}',
        name: "passenger ship",
    },
    Emoji {
        ch: '\u{1f6f4}',
        name: "scooter",
    },
    Emoji {
        ch: '\u{1f6f5}',
        name: "motor scooter",
    },
    Emoji {
        ch: '\u{1f6f6}',
        name: "canoe",
    },
    Emoji {
        ch: '\u{1f6f7}',
        name: "sled",
    },
    Emoji {
        ch: '\u{1f6f8}',
        name: "flying saucer",
    },
    Emoji {
        ch: '\u{1f6f9}',
        name: "skateboard",
    },
    Emoji {
        ch: '\u{1f6fa}',
        name: "auto rickshaw",
    },
    Emoji {
        ch: '\u{1f6fb}',
        name: "pickup truck",
    },
    Emoji {
        ch: '\u{1f6fc}',
        name: "roller skate",
    },
    Emoji {
        ch: '\u{1f7e0}',
        name: "large orange circle",
    },
    Emoji {
        ch: '\u{1f7e1}',
        name: "large yellow circle",
    },
    Emoji {
        ch: '\u{1f7e2}',
        name: "large green circle",
    },
    Emoji {
        ch: '\u{1f7e3}',
        name: "large purple circle",
    },
    Emoji {
        ch: '\u{1f7e4}',
        name: "large brown circle",
    },
    Emoji {
        ch: '\u{1f7e5}',
        name: "large red square",
    },
    Emoji {
        ch: '\u{1f7e6}',
        name: "large blue square",
    },
    Emoji {
        ch: '\u{1f7e7}',
        name: "large orange square",
    },
    Emoji {
        ch: '\u{1f7e8}',
        name: "large yellow square",
    },
    Emoji {
        ch: '\u{1f7e9}',
        name: "large green square",
    },
    Emoji {
        ch: '\u{1f7ea}',
        name: "large purple square",
    },
    Emoji {
        ch: '\u{1f7eb}',
        name: "large brown square",
    },
    Emoji {
        ch: '\u{1f7f0}',
        name: "heavy equals sign",
    },
    Emoji {
        ch: '\u{1f90c}',
        name: "pinched fingers",
    },
    Emoji {
        ch: '\u{1f90d}',
        name: "white heart",
    },
    Emoji {
        ch: '\u{1f90e}',
        name: "brown heart",
    },
    Emoji {
        ch: '\u{1f90f}',
        name: "pinching hand",
    },
    Emoji {
        ch: '\u{1f910}',
        name: "zipper-mouth face",
    },
    Emoji {
        ch: '\u{1f911}',
        name: "money-mouth face",
    },
    Emoji {
        ch: '\u{1f912}',
        name: "face with thermometer",
    },
    Emoji {
        ch: '\u{1f913}',
        name: "nerd face",
    },
    Emoji {
        ch: '\u{1f915}',
        name: "face with head-bandage",
    },
    Emoji {
        ch: '\u{1f916}',
        name: "robot face",
    },
    Emoji {
        ch: '\u{1f917}',
        name: "hugging face",
    },
    Emoji {
        ch: '\u{1f918}',
        name: "sign of the horns",
    },
    Emoji {
        ch: '\u{1f919}',
        name: "call me hand",
    },
    Emoji {
        ch: '\u{1f91a}',
        name: "raised back of hand",
    },
    Emoji {
        ch: '\u{1f91b}',
        name: "left-facing fist",
    },
    Emoji {
        ch: '\u{1f91c}',
        name: "right-facing fist",
    },
    Emoji {
        ch: '\u{1f91e}',
        name: "hand with index and middle fingers crossed",
    },
    Emoji {
        ch: '\u{1f91f}',
        name: "i love you hand sign",
    },
    Emoji {
        ch: '\u{1f920}',
        name: "face with cowboy hat",
    },
    Emoji {
        ch: '\u{1f921}',
        name: "clown face",
    },
    Emoji {
        ch: '\u{1f922}',
        name: "nauseated face",
    },
    Emoji {
        ch: '\u{1f923}',
        name: "rolling on the floor laughing",
    },
    Emoji {
        ch: '\u{1f924}',
        name: "drooling face",
    },
    Emoji {
        ch: '\u{1f925}',
        name: "lying face",
    },
    Emoji {
        ch: '\u{1f926}',
        name: "face palm",
    },
    Emoji {
        ch: '\u{1f927}',
        name: "sneezing face",
    },
    Emoji {
        ch: '\u{1f928}',
        name: "face with one eyebrow raised",
    },
    Emoji {
        ch: '\u{1f929}',
        name: "grinning face with star eyes",
    },
    Emoji {
        ch: '\u{1f92a}',
        name: "grinning face with one large and one small eye",
    },
    Emoji {
        ch: '\u{1f92b}',
        name: "face with finger covering closed lips",
    },
    Emoji {
        ch: '\u{1f92c}',
        name: "serious face with symbols covering mouth",
    },
    Emoji {
        ch: '\u{1f92d}',
        name: "smiling face with smiling eyes and hand covering mouth",
    },
    Emoji {
        ch: '\u{1f92e}',
        name: "face with open mouth vomiting",
    },
    Emoji {
        ch: '\u{1f92f}',
        name: "shocked face with exploding head",
    },
    Emoji {
        ch: '\u{1f930}',
        name: "pregnant woman",
    },
    Emoji {
        ch: '\u{1f931}',
        name: "breast-feeding",
    },
    Emoji {
        ch: '\u{1f932}',
        name: "palms up together",
    },
    Emoji {
        ch: '\u{1f933}',
        name: "selfie",
    },
    Emoji {
        ch: '\u{1f934}',
        name: "prince",
    },
    Emoji {
        ch: '\u{1f935}',
        name: "man in tuxedo",
    },
    Emoji {
        ch: '\u{1f936}',
        name: "mother christmas",
    },
    Emoji {
        ch: '\u{1f937}',
        name: "shrug",
    },
    Emoji {
        ch: '\u{1f938}',
        name: "person doing cartwheel",
    },
    Emoji {
        ch: '\u{1f939}',
        name: "juggling",
    },
    Emoji {
        ch: '\u{1f93a}',
        name: "fencer",
    },
    Emoji {
        ch: '\u{1f93c}',
        name: "wrestlers",
    },
    Emoji {
        ch: '\u{1f93d}',
        name: "water polo",
    },
    Emoji {
        ch: '\u{1f93e}',
        name: "handball",
    },
    Emoji {
        ch: '\u{1f93f}',
        name: "diving mask",
    },
    Emoji {
        ch: '\u{1f940}',
        name: "wilted flower",
    },
    Emoji {
        ch: '\u{1f941}',
        name: "drum with drumsticks",
    },
    Emoji {
        ch: '\u{1f942}',
        name: "clinking glasses",
    },
    Emoji {
        ch: '\u{1f943}',
        name: "tumbler glass",
    },
    Emoji {
        ch: '\u{1f944}',
        name: "spoon",
    },
    Emoji {
        ch: '\u{1f945}',
        name: "goal net",
    },
    Emoji {
        ch: '\u{1f947}',
        name: "first place medal",
    },
    Emoji {
        ch: '\u{1f948}',
        name: "second place medal",
    },
    Emoji {
        ch: '\u{1f949}',
        name: "third place medal",
    },
    Emoji {
        ch: '\u{1f94a}',
        name: "boxing glove",
    },
    Emoji {
        ch: '\u{1f94b}',
        name: "martial arts uniform",
    },
    Emoji {
        ch: '\u{1f94c}',
        name: "curling stone",
    },
    Emoji {
        ch: '\u{1f94d}',
        name: "lacrosse stick and ball",
    },
    Emoji {
        ch: '\u{1f94e}',
        name: "softball",
    },
    Emoji {
        ch: '\u{1f94f}',
        name: "flying disc",
    },
    Emoji {
        ch: '\u{1f950}',
        name: "croissant",
    },
    Emoji {
        ch: '\u{1f951}',
        name: "avocado",
    },
    Emoji {
        ch: '\u{1f952}',
        name: "cucumber",
    },
    Emoji {
        ch: '\u{1f953}',
        name: "bacon",
    },
    Emoji {
        ch: '\u{1f954}',
        name: "potato",
    },
    Emoji {
        ch: '\u{1f955}',
        name: "carrot",
    },
    Emoji {
        ch: '\u{1f956}',
        name: "baguette bread",
    },
    Emoji {
        ch: '\u{1f957}',
        name: "green salad",
    },
    Emoji {
        ch: '\u{1f958}',
        name: "shallow pan of food",
    },
    Emoji {
        ch: '\u{1f959}',
        name: "stuffed flatbread",
    },
    Emoji {
        ch: '\u{1f95a}',
        name: "egg",
    },
    Emoji {
        ch: '\u{1f95b}',
        name: "glass of milk",
    },
    Emoji {
        ch: '\u{1f95c}',
        name: "peanuts",
    },
    Emoji {
        ch: '\u{1f95d}',
        name: "kiwifruit",
    },
    Emoji {
        ch: '\u{1f95e}',
        name: "pancakes",
    },
    Emoji {
        ch: '\u{1f95f}',
        name: "dumpling",
    },
    Emoji {
        ch: '\u{1f960}',
        name: "fortune cookie",
    },
    Emoji {
        ch: '\u{1f961}',
        name: "takeout box",
    },
    Emoji {
        ch: '\u{1f962}',
        name: "chopsticks",
    },
    Emoji {
        ch: '\u{1f963}',
        name: "bowl with spoon",
    },
    Emoji {
        ch: '\u{1f964}',
        name: "cup with straw",
    },
    Emoji {
        ch: '\u{1f965}',
        name: "coconut",
    },
    Emoji {
        ch: '\u{1f966}',
        name: "broccoli",
    },
    Emoji {
        ch: '\u{1f967}',
        name: "pie",
    },
    Emoji {
        ch: '\u{1f968}',
        name: "pretzel",
    },
    Emoji {
        ch: '\u{1f969}',
        name: "cut of meat",
    },
    Emoji {
        ch: '\u{1f96a}',
        name: "sandwich",
    },
    Emoji {
        ch: '\u{1f96b}',
        name: "canned food",
    },
    Emoji {
        ch: '\u{1f96c}',
        name: "leafy green",
    },
    Emoji {
        ch: '\u{1f96d}',
        name: "mango",
    },
    Emoji {
        ch: '\u{1f96e}',
        name: "moon cake",
    },
    Emoji {
        ch: '\u{1f96f}',
        name: "bagel",
    },
    Emoji {
        ch: '\u{1f970}',
        name: "smiling face with smiling eyes and three hearts",
    },
    Emoji {
        ch: '\u{1f971}',
        name: "yawning face",
    },
    Emoji {
        ch: '\u{1f972}',
        name: "smiling face with tear",
    },
    Emoji {
        ch: '\u{1f973}',
        name: "face with party horn and party hat",
    },
    Emoji {
        ch: '\u{1f974}',
        name: "face with uneven eyes and wavy mouth",
    },
    Emoji {
        ch: '\u{1f975}',
        name: "overheated face",
    },
    Emoji {
        ch: '\u{1f976}',
        name: "freezing face",
    },
    Emoji {
        ch: '\u{1f977}',
        name: "ninja",
    },
    Emoji {
        ch: '\u{1f978}',
        name: "disguised face",
    },
    Emoji {
        ch: '\u{1f979}',
        name: "face holding back tears",
    },
    Emoji {
        ch: '\u{1f97a}',
        name: "face with pleading eyes",
    },
    Emoji {
        ch: '\u{1f97b}',
        name: "sari",
    },
    Emoji {
        ch: '\u{1f97c}',
        name: "lab coat",
    },
    Emoji {
        ch: '\u{1f97d}',
        name: "goggles",
    },
    Emoji {
        ch: '\u{1f97e}',
        name: "hiking boot",
    },
    Emoji {
        ch: '\u{1f97f}',
        name: "flat shoe",
    },
    Emoji {
        ch: '\u{1f980}',
        name: "crab",
    },
    Emoji {
        ch: '\u{1f981}',
        name: "lion face",
    },
    Emoji {
        ch: '\u{1f982}',
        name: "scorpion",
    },
    Emoji {
        ch: '\u{1f983}',
        name: "turkey",
    },
    Emoji {
        ch: '\u{1f984}',
        name: "unicorn face",
    },
    Emoji {
        ch: '\u{1f985}',
        name: "eagle",
    },
    Emoji {
        ch: '\u{1f986}',
        name: "duck",
    },
    Emoji {
        ch: '\u{1f987}',
        name: "bat",
    },
    Emoji {
        ch: '\u{1f988}',
        name: "shark",
    },
    Emoji {
        ch: '\u{1f989}',
        name: "owl",
    },
    Emoji {
        ch: '\u{1f98a}',
        name: "fox face",
    },
    Emoji {
        ch: '\u{1f98b}',
        name: "butterfly",
    },
    Emoji {
        ch: '\u{1f98c}',
        name: "deer",
    },
    Emoji {
        ch: '\u{1f98d}',
        name: "gorilla",
    },
    Emoji {
        ch: '\u{1f98e}',
        name: "lizard",
    },
    Emoji {
        ch: '\u{1f98f}',
        name: "rhinoceros",
    },
    Emoji {
        ch: '\u{1f990}',
        name: "shrimp",
    },
    Emoji {
        ch: '\u{1f991}',
        name: "squid",
    },
    Emoji {
        ch: '\u{1f992}',
        name: "giraffe face",
    },
    Emoji {
        ch: '\u{1f993}',
        name: "zebra face",
    },
    Emoji {
        ch: '\u{1f994}',
        name: "hedgehog",
    },
    Emoji {
        ch: '\u{1f995}',
        name: "sauropod",
    },
    Emoji {
        ch: '\u{1f996}',
        name: "t-rex",
    },
    Emoji {
        ch: '\u{1f997}',
        name: "cricket",
    },
    Emoji {
        ch: '\u{1f998}',
        name: "kangaroo",
    },
    Emoji {
        ch: '\u{1f999}',
        name: "llama",
    },
    Emoji {
        ch: '\u{1f99a}',
        name: "peacock",
    },
    Emoji {
        ch: '\u{1f99b}',
        name: "hippopotamus",
    },
    Emoji {
        ch: '\u{1f99c}',
        name: "parrot",
    },
    Emoji {
        ch: '\u{1f99d}',
        name: "raccoon",
    },
    Emoji {
        ch: '\u{1f99e}',
        name: "lobster",
    },
    Emoji {
        ch: '\u{1f99f}',
        name: "mosquito",
    },
    Emoji {
        ch: '\u{1f9a0}',
        name: "microbe",
    },
    Emoji {
        ch: '\u{1f9a1}',
        name: "badger",
    },
    Emoji {
        ch: '\u{1f9a2}',
        name: "swan",
    },
    Emoji {
        ch: '\u{1f9a3}',
        name: "mammoth",
    },
    Emoji {
        ch: '\u{1f9a4}',
        name: "dodo",
    },
    Emoji {
        ch: '\u{1f9a5}',
        name: "sloth",
    },
    Emoji {
        ch: '\u{1f9a6}',
        name: "otter",
    },
    Emoji {
        ch: '\u{1f9a7}',
        name: "orangutan",
    },
    Emoji {
        ch: '\u{1f9a8}',
        name: "skunk",
    },
    Emoji {
        ch: '\u{1f9a9}',
        name: "flamingo",
    },
    Emoji {
        ch: '\u{1f9aa}',
        name: "oyster",
    },
    Emoji {
        ch: '\u{1f9ab}',
        name: "beaver",
    },
    Emoji {
        ch: '\u{1f9ac}',
        name: "bison",
    },
    Emoji {
        ch: '\u{1f9ad}',
        name: "seal",
    },
    Emoji {
        ch: '\u{1f9ae}',
        name: "guide dog",
    },
    Emoji {
        ch: '\u{1f9af}',
        name: "probing cane",
    },
    Emoji {
        ch: '\u{1f9b4}',
        name: "bone",
    },
    Emoji {
        ch: '\u{1f9b5}',
        name: "leg",
    },
    Emoji {
        ch: '\u{1f9b6}',
        name: "foot",
    },
    Emoji {
        ch: '\u{1f9b7}',
        name: "tooth",
    },
    Emoji {
        ch: '\u{1f9b8}',
        name: "superhero",
    },
    Emoji {
        ch: '\u{1f9b9}',
        name: "supervillain",
    },
    Emoji {
        ch: '\u{1f9ba}',
        name: "safety vest",
    },
    Emoji {
        ch: '\u{1f9bb}',
        name: "ear with hearing aid",
    },
    Emoji {
        ch: '\u{1f9bc}',
        name: "motorized wheelchair",
    },
    Emoji {
        ch: '\u{1f9bd}',
        name: "manual wheelchair",
    },
    Emoji {
        ch: '\u{1f9be}',
        name: "mechanical arm",
    },
    Emoji {
        ch: '\u{1f9bf}',
        name: "mechanical leg",
    },
    Emoji {
        ch: '\u{1f9c0}',
        name: "cheese wedge",
    },
    Emoji {
        ch: '\u{1f9c1}',
        name: "cupcake",
    },
    Emoji {
        ch: '\u{1f9c2}',
        name: "salt shaker",
    },
    Emoji {
        ch: '\u{1f9c3}',
        name: "beverage box",
    },
    Emoji {
        ch: '\u{1f9c4}',
        name: "garlic",
    },
    Emoji {
        ch: '\u{1f9c5}',
        name: "onion",
    },
    Emoji {
        ch: '\u{1f9c6}',
        name: "falafel",
    },
    Emoji {
        ch: '\u{1f9c7}',
        name: "waffle",
    },
    Emoji {
        ch: '\u{1f9c8}',
        name: "butter",
    },
    Emoji {
        ch: '\u{1f9c9}',
        name: "mate drink",
    },
    Emoji {
        ch: '\u{1f9ca}',
        name: "ice cube",
    },
    Emoji {
        ch: '\u{1f9cb}',
        name: "bubble tea",
    },
    Emoji {
        ch: '\u{1f9cc}',
        name: "troll",
    },
    Emoji {
        ch: '\u{1f9cd}',
        name: "standing person",
    },
    Emoji {
        ch: '\u{1f9ce}',
        name: "kneeling person",
    },
    Emoji {
        ch: '\u{1f9cf}',
        name: "deaf person",
    },
    Emoji {
        ch: '\u{1f9d0}',
        name: "face with monocle",
    },
    Emoji {
        ch: '\u{1f9d1}',
        name: "adult",
    },
    Emoji {
        ch: '\u{1f9d2}',
        name: "child",
    },
    Emoji {
        ch: '\u{1f9d3}',
        name: "older adult",
    },
    Emoji {
        ch: '\u{1f9d4}',
        name: "bearded person",
    },
    Emoji {
        ch: '\u{1f9d5}',
        name: "person with headscarf",
    },
    Emoji {
        ch: '\u{1f9d6}',
        name: "person in steamy room",
    },
    Emoji {
        ch: '\u{1f9d7}',
        name: "person climbing",
    },
    Emoji {
        ch: '\u{1f9d8}',
        name: "person in lotus position",
    },
    Emoji {
        ch: '\u{1f9d9}',
        name: "mage",
    },
    Emoji {
        ch: '\u{1f9da}',
        name: "fairy",
    },
    Emoji {
        ch: '\u{1f9db}',
        name: "vampire",
    },
    Emoji {
        ch: '\u{1f9dc}',
        name: "merperson",
    },
    Emoji {
        ch: '\u{1f9dd}',
        name: "elf",
    },
    Emoji {
        ch: '\u{1f9de}',
        name: "genie",
    },
    Emoji {
        ch: '\u{1f9df}',
        name: "zombie",
    },
    Emoji {
        ch: '\u{1f9e0}',
        name: "brain",
    },
    Emoji {
        ch: '\u{1f9e1}',
        name: "orange heart",
    },
    Emoji {
        ch: '\u{1f9e2}',
        name: "billed cap",
    },
    Emoji {
        ch: '\u{1f9e3}',
        name: "scarf",
    },
    Emoji {
        ch: '\u{1f9e4}',
        name: "gloves",
    },
    Emoji {
        ch: '\u{1f9e5}',
        name: "coat",
    },
    Emoji {
        ch: '\u{1f9e6}',
        name: "socks",
    },
    Emoji {
        ch: '\u{1f9e7}',
        name: "red gift envelope",
    },
    Emoji {
        ch: '\u{1f9e8}',
        name: "firecracker",
    },
    Emoji {
        ch: '\u{1f9e9}',
        name: "jigsaw puzzle piece",
    },
    Emoji {
        ch: '\u{1f9ea}',
        name: "test tube",
    },
    Emoji {
        ch: '\u{1f9eb}',
        name: "petri dish",
    },
    Emoji {
        ch: '\u{1f9ec}',
        name: "dna double helix",
    },
    Emoji {
        ch: '\u{1f9ed}',
        name: "compass",
    },
    Emoji {
        ch: '\u{1f9ee}',
        name: "abacus",
    },
    Emoji {
        ch: '\u{1f9ef}',
        name: "fire extinguisher",
    },
    Emoji {
        ch: '\u{1f9f0}',
        name: "toolbox",
    },
    Emoji {
        ch: '\u{1f9f1}',
        name: "brick",
    },
    Emoji {
        ch: '\u{1f9f2}',
        name: "magnet",
    },
    Emoji {
        ch: '\u{1f9f3}',
        name: "luggage",
    },
    Emoji {
        ch: '\u{1f9f4}',
        name: "lotion bottle",
    },
    Emoji {
        ch: '\u{1f9f5}',
        name: "spool of thread",
    },
    Emoji {
        ch: '\u{1f9f6}',
        name: "ball of yarn",
    },
    Emoji {
        ch: '\u{1f9f7}',
        name: "safety pin",
    },
    Emoji {
        ch: '\u{1f9f8}',
        name: "teddy bear",
    },
    Emoji {
        ch: '\u{1f9f9}',
        name: "broom",
    },
    Emoji {
        ch: '\u{1f9fa}',
        name: "basket",
    },
    Emoji {
        ch: '\u{1f9fb}',
        name: "roll of paper",
    },
    Emoji {
        ch: '\u{1f9fc}',
        name: "bar of soap",
    },
    Emoji {
        ch: '\u{1f9fd}',
        name: "sponge",
    },
    Emoji {
        ch: '\u{1f9fe}',
        name: "receipt",
    },
    Emoji {
        ch: '\u{1f9ff}',
        name: "nazar amulet",
    },
    Emoji {
        ch: '\u{1fa70}',
        name: "ballet shoes",
    },
    Emoji {
        ch: '\u{1fa71}',
        name: "one-piece swimsuit",
    },
    Emoji {
        ch: '\u{1fa72}',
        name: "briefs",
    },
    Emoji {
        ch: '\u{1fa73}',
        name: "shorts",
    },
    Emoji {
        ch: '\u{1fa74}',
        name: "thong sandal",
    },
    Emoji {
        ch: '\u{1fa75}',
        name: "light blue heart",
    },
    Emoji {
        ch: '\u{1fa76}',
        name: "grey heart",
    },
    Emoji {
        ch: '\u{1fa77}',
        name: "pink heart",
    },
    Emoji {
        ch: '\u{1fa78}',
        name: "drop of blood",
    },
    Emoji {
        ch: '\u{1fa79}',
        name: "adhesive bandage",
    },
    Emoji {
        ch: '\u{1fa7a}',
        name: "stethoscope",
    },
    Emoji {
        ch: '\u{1fa7b}',
        name: "x-ray",
    },
    Emoji {
        ch: '\u{1fa7c}',
        name: "crutch",
    },
    Emoji {
        ch: '\u{1fa80}',
        name: "yo-yo",
    },
    Emoji {
        ch: '\u{1fa81}',
        name: "kite",
    },
    Emoji {
        ch: '\u{1fa82}',
        name: "parachute",
    },
    Emoji {
        ch: '\u{1fa83}',
        name: "boomerang",
    },
    Emoji {
        ch: '\u{1fa84}',
        name: "magic wand",
    },
    Emoji {
        ch: '\u{1fa85}',
        name: "pinata",
    },
    Emoji {
        ch: '\u{1fa86}',
        name: "nesting dolls",
    },
    Emoji {
        ch: '\u{1fa87}',
        name: "maracas",
    },
    Emoji {
        ch: '\u{1fa88}',
        name: "flute",
    },
    Emoji {
        ch: '\u{1fa89}',
        name: "harp",
    },
    Emoji {
        ch: '\u{1fa8a}',
        name: "trombone",
    },
    Emoji {
        ch: '\u{1fa8e}',
        name: "treasure chest",
    },
    Emoji {
        ch: '\u{1fa8f}',
        name: "shovel",
    },
    Emoji {
        ch: '\u{1fa90}',
        name: "ringed planet",
    },
    Emoji {
        ch: '\u{1fa91}',
        name: "chair",
    },
    Emoji {
        ch: '\u{1fa92}',
        name: "razor",
    },
    Emoji {
        ch: '\u{1fa93}',
        name: "axe",
    },
    Emoji {
        ch: '\u{1fa94}',
        name: "diya lamp",
    },
    Emoji {
        ch: '\u{1fa95}',
        name: "banjo",
    },
    Emoji {
        ch: '\u{1fa96}',
        name: "military helmet",
    },
    Emoji {
        ch: '\u{1fa97}',
        name: "accordion",
    },
    Emoji {
        ch: '\u{1fa98}',
        name: "long drum",
    },
    Emoji {
        ch: '\u{1fa99}',
        name: "coin",
    },
    Emoji {
        ch: '\u{1fa9a}',
        name: "carpentry saw",
    },
    Emoji {
        ch: '\u{1fa9b}',
        name: "screwdriver",
    },
    Emoji {
        ch: '\u{1fa9c}',
        name: "ladder",
    },
    Emoji {
        ch: '\u{1fa9d}',
        name: "hook",
    },
    Emoji {
        ch: '\u{1fa9e}',
        name: "mirror",
    },
    Emoji {
        ch: '\u{1fa9f}',
        name: "window",
    },
    Emoji {
        ch: '\u{1faa0}',
        name: "plunger",
    },
    Emoji {
        ch: '\u{1faa1}',
        name: "sewing needle",
    },
    Emoji {
        ch: '\u{1faa2}',
        name: "knot",
    },
    Emoji {
        ch: '\u{1faa3}',
        name: "bucket",
    },
    Emoji {
        ch: '\u{1faa4}',
        name: "mouse trap",
    },
    Emoji {
        ch: '\u{1faa5}',
        name: "toothbrush",
    },
    Emoji {
        ch: '\u{1faa6}',
        name: "headstone",
    },
    Emoji {
        ch: '\u{1faa7}',
        name: "placard",
    },
    Emoji {
        ch: '\u{1faa8}',
        name: "rock",
    },
    Emoji {
        ch: '\u{1faa9}',
        name: "mirror ball",
    },
    Emoji {
        ch: '\u{1faaa}',
        name: "identification card",
    },
    Emoji {
        ch: '\u{1faab}',
        name: "low battery",
    },
    Emoji {
        ch: '\u{1faac}',
        name: "hamsa",
    },
    Emoji {
        ch: '\u{1faad}',
        name: "folding hand fan",
    },
    Emoji {
        ch: '\u{1faae}',
        name: "hair pick",
    },
    Emoji {
        ch: '\u{1faaf}',
        name: "khanda",
    },
    Emoji {
        ch: '\u{1fab0}',
        name: "fly",
    },
    Emoji {
        ch: '\u{1fab1}',
        name: "worm",
    },
    Emoji {
        ch: '\u{1fab2}',
        name: "beetle",
    },
    Emoji {
        ch: '\u{1fab3}',
        name: "cockroach",
    },
    Emoji {
        ch: '\u{1fab4}',
        name: "potted plant",
    },
    Emoji {
        ch: '\u{1fab5}',
        name: "wood",
    },
    Emoji {
        ch: '\u{1fab6}',
        name: "feather",
    },
    Emoji {
        ch: '\u{1fab7}',
        name: "lotus",
    },
    Emoji {
        ch: '\u{1fab8}',
        name: "coral",
    },
    Emoji {
        ch: '\u{1fab9}',
        name: "empty nest",
    },
    Emoji {
        ch: '\u{1faba}',
        name: "nest with eggs",
    },
    Emoji {
        ch: '\u{1fabb}',
        name: "hyacinth",
    },
    Emoji {
        ch: '\u{1fabc}',
        name: "jellyfish",
    },
    Emoji {
        ch: '\u{1fabd}',
        name: "wing",
    },
    Emoji {
        ch: '\u{1fabe}',
        name: "leafless tree",
    },
    Emoji {
        ch: '\u{1fabf}',
        name: "goose",
    },
    Emoji {
        ch: '\u{1fac0}',
        name: "anatomical heart",
    },
    Emoji {
        ch: '\u{1fac1}',
        name: "lungs",
    },
    Emoji {
        ch: '\u{1fac2}',
        name: "people hugging",
    },
    Emoji {
        ch: '\u{1fac3}',
        name: "pregnant man",
    },
    Emoji {
        ch: '\u{1fac4}',
        name: "pregnant person",
    },
    Emoji {
        ch: '\u{1fac5}',
        name: "person with crown",
    },
    Emoji {
        ch: '\u{1fac6}',
        name: "fingerprint",
    },
    Emoji {
        ch: '\u{1fac8}',
        name: "hairy creature",
    },
    Emoji {
        ch: '\u{1facd}',
        name: "orca",
    },
    Emoji {
        ch: '\u{1face}',
        name: "moose",
    },
    Emoji {
        ch: '\u{1facf}',
        name: "donkey",
    },
    Emoji {
        ch: '\u{1fad0}',
        name: "blueberries",
    },
    Emoji {
        ch: '\u{1fad1}',
        name: "bell pepper",
    },
    Emoji {
        ch: '\u{1fad2}',
        name: "olive",
    },
    Emoji {
        ch: '\u{1fad3}',
        name: "flatbread",
    },
    Emoji {
        ch: '\u{1fad4}',
        name: "tamale",
    },
    Emoji {
        ch: '\u{1fad5}',
        name: "fondue",
    },
    Emoji {
        ch: '\u{1fad6}',
        name: "teapot",
    },
    Emoji {
        ch: '\u{1fad7}',
        name: "pouring liquid",
    },
    Emoji {
        ch: '\u{1fad8}',
        name: "beans",
    },
    Emoji {
        ch: '\u{1fad9}',
        name: "jar",
    },
    Emoji {
        ch: '\u{1fada}',
        name: "ginger root",
    },
    Emoji {
        ch: '\u{1fadb}',
        name: "pea pod",
    },
    Emoji {
        ch: '\u{1fadc}',
        name: "root vegetable",
    },
    Emoji {
        ch: '\u{1fadf}',
        name: "splatter",
    },
    Emoji {
        ch: '\u{1fae0}',
        name: "melting face",
    },
    Emoji {
        ch: '\u{1fae1}',
        name: "saluting face",
    },
    Emoji {
        ch: '\u{1fae2}',
        name: "face with open eyes and hand over mouth",
    },
    Emoji {
        ch: '\u{1fae3}',
        name: "face with peeking eye",
    },
    Emoji {
        ch: '\u{1fae4}',
        name: "face with diagonal mouth",
    },
    Emoji {
        ch: '\u{1fae5}',
        name: "dotted line face",
    },
    Emoji {
        ch: '\u{1fae6}',
        name: "biting lip",
    },
    Emoji {
        ch: '\u{1fae7}',
        name: "bubbles",
    },
    Emoji {
        ch: '\u{1fae8}',
        name: "shaking face",
    },
    Emoji {
        ch: '\u{1fae9}',
        name: "face with bags under eyes",
    },
    Emoji {
        ch: '\u{1faea}',
        name: "distorted face",
    },
    Emoji {
        ch: '\u{1faef}',
        name: "fight cloud",
    },
    Emoji {
        ch: '\u{1faf0}',
        name: "hand with index finger and thumb crossed",
    },
    Emoji {
        ch: '\u{1faf1}',
        name: "rightwards hand",
    },
    Emoji {
        ch: '\u{1faf2}',
        name: "leftwards hand",
    },
    Emoji {
        ch: '\u{1faf3}',
        name: "palm down hand",
    },
    Emoji {
        ch: '\u{1faf4}',
        name: "palm up hand",
    },
    Emoji {
        ch: '\u{1faf5}',
        name: "index pointing at the viewer",
    },
    Emoji {
        ch: '\u{1faf6}',
        name: "heart hands",
    },
    Emoji {
        ch: '\u{1faf7}',
        name: "leftwards pushing hand",
    },
    Emoji {
        ch: '\u{1faf8}',
        name: "rightwards pushing hand",
    },
];
