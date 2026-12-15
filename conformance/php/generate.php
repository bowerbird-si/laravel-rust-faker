<?php

declare(strict_types=1);

/**
 * Generates deterministic PHP parity fixtures from fakerphp/faker v1.24.1.
 *
 * Synthetic-data rule: personal-identifier formatters are NEVER written in
 * plaintext. Only their SHA-256 digest, byte length, format regex, and
 * checksum assertion are recorded.
 */

require __DIR__ . '/vendor/autoload.php';

date_default_timezone_set('UTC');

use Composer\InstalledVersions;
use Faker\Calculator\Ean;
use Faker\Calculator\Iban;
use Faker\Calculator\Isbn;
use Faker\Calculator\Luhn;
use Faker\Factory;
use Faker\Provider\Biased;
use Faker\Provider\DateTime as FakerDateTime;

const FIXED_NOW = 1700000000; // 2023-11-14T22:13:20+0000
const FIXTURES_DIR = __DIR__ . '/../fixtures';

if (!is_dir(FIXTURES_DIR)) {
    mkdir(FIXTURES_DIR, 0755, true);
}

function writeJson(string $filename, array $data): void
{
    $json = json_encode($data, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
    if ($json === false) {
        throw new RuntimeException("Failed to encode JSON for {$filename}");
    }
    file_put_contents(FIXTURES_DIR . '/' . $filename, $json . "\n");
}

function assertMatches(string $pattern, string $value, string $caseId): void
{
    if (preg_match($pattern, $value) !== 1) {
        throw new RuntimeException("Case {$caseId} failed format regex {$pattern}");
    }
}

function assertChecksum(string $checksum, string $value, string $caseId): void
{
    $ok = match ($checksum) {
        'none' => true,
        'luhn' => Luhn::isValid(preg_replace('/[^0-9]/', '', $value)),
        'iban_mod97' => Iban::isValid($value),
        'ean' => Ean::isValid($value),
        'isbn10' => Isbn::isValid($value),
        'bsn_11' => verifyBsn($value),
        'be_rrn_mod97' => verifyBeRrn($value),
        'be_vat_mod97' => verifyBeVat($value),
        'fr_nir_mod97' => verifyFrNir($value),
        'fr_vat_mod97' => verifyFrVat($value),
        'gb_vat_mod97' => verifyGbVat($value),
        'us_routing' => verifyUsRouting($value),
        default => throw new RuntimeException("Unknown checksum {$checksum} for {$caseId}"),
    };
    if (!$ok) {
        throw new RuntimeException("Case {$caseId} failed checksum {$checksum}");
    }
}

function verifyBsn(string $bsn): bool
{
    if (preg_match('/^\d{9}$/', $bsn) !== 1) {
        return false;
    }
    $sum = 0;
    for ($i = 0; $i < 8; ++$i) {
        $sum += (9 - $i) * (int) $bsn[$i];
    }
    $sum -= (int) $bsn[8];
    return ($sum % 11) === 0;
}

function verifyBeRrn(string $rrn): bool
{
    if (preg_match('/^\d{11}$/', $rrn) !== 1) {
        return false;
    }
    $base = (int) substr($rrn, 0, 9);
    $check = (int) substr($rrn, 9, 2);
    $pre2000 = (97 - ($base % 97)) === $check;
    $post2000 = (97 - ((2000000000 + $base) % 97)) === $check;
    return $pre2000 || $post2000;
}

function verifyBeVat(string $vat): bool
{
    $digits = preg_replace('/[^0-9]/', '', $vat);
    if (strlen($digits) !== 10 || $digits[0] !== '0') {
        return false;
    }
    $firstSeven = (int) substr($digits, 1, 7);
    $check = (int) substr($digits, 8, 2);
    return (97 - ($firstSeven % 97)) === $check;
}

function verifyFrNir(string $nir): bool
{
    $clean = str_replace(' ', '', $nir);
    if (strlen($clean) !== 15) {
        return false;
    }
    $body = substr($clean, 0, 13);
    $key = (int) substr($clean, 13, 2);
    $num = str_replace(['2A', '2B'], ['19', '18'], $body);
    return (97 - ((int) $num % 97)) === $key;
}

function verifyFrVat(string $vat): bool
{
    $clean = str_replace(' ', '', $vat);
    if (preg_match('/^FR(\d{2})(\d{9})$/', $clean, $m) !== 1) {
        return false;
    }
    $key = (int) $m[1];
    $siren = $m[2];
    return Luhn::isValid($siren) && ((12 + 3 * ((int) $siren % 97)) % 97) === $key;
}

function verifyGbVat(string $vat): bool
{
    if (preg_match('/^GB(\d{3}) (\d{4}) (\d{2})(?: \d{3})?$/', $vat, $m) === 1) {
        $input = $m[1] . $m[2];
        $expected = \Faker\Provider\en_GB\Company::calculateModulus97($input);
        return $m[3] === $expected;
    }
    return preg_match('/^GB(GD\d{3}|HA\d{3})$/', $vat) === 1;
}

function verifyUsRouting(string $routing): bool
{
    if (preg_match('/^\d{9}$/', $routing) !== 1) {
        return false;
    }
    $check = \Faker\Provider\en_US\Payment::calculateRoutingNumberChecksum(substr($routing, 0, 8));
    return (int) $routing[8] === $check;
}

function sha256Case(
    string $id,
    string $ability,
    string $locale,
    int $seed,
    string $method,
    array $args,
    string $value,
    string $formatPattern,
    string $checksum = 'none',
    ?array $extra = null
): array {
    assertMatches($formatPattern, $value, $id);
    assertChecksum($checksum, $value, $id);
    $case = [
        'id' => $id,
        'ability' => $ability,
        'locale' => $locale,
        'seed' => $seed,
        'method' => $method,
        'args' => $args,
        'mode' => 'sha256',
        'sha256' => hash('sha256', $value),
        'length' => strlen($value),
        'format_pattern' => $formatPattern,
        'checksum' => $checksum,
    ];
    if ($extra !== null) {
        $case['extra'] = $extra;
    }
    return $case;
}

function plainCase(
    string $id,
    string $ability,
    string $locale,
    int $seed,
    string $method,
    array $args,
    mixed $expected
): array {
    return [
        'id' => $id,
        'ability' => $ability,
        'locale' => $locale,
        'seed' => $seed,
        'method' => $method,
        'args' => $args,
        'mode' => 'plain',
        'expected' => $expected,
    ];
}

// =========================================================================
// 1. RNG (PHP MT19937)
// =========================================================================
$rngCases = [];
foreach ([0, 1, 42, 12345, -1, -42, 2147483647] as $seed) {
    mt_srand($seed, MT_RAND_MT19937);
    $raw = [];
    for ($i = 0; $i < 16; ++$i) {
        $raw[] = mt_rand();
    }
    $rngCases[] = [
        'id' => 'rng-raw-seed-' . ($seed < 0 ? 'neg' . abs($seed) : (string) $seed),
        'ability' => 'rng.mt_rand',
        'seed' => $seed,
        'mode' => 'plain',
        'op' => 'raw',
        'count' => 16,
        'expected' => $raw,
    ];
}

$rangeSpecs = [
    ['id' => 'rng-range-0-9', 'seed' => 42, 'min' => 0, 'max' => 9, 'count' => 24],
    ['id' => 'rng-range-0-100', 'seed' => 42, 'min' => 0, 'max' => 100, 'count' => 24],
    ['id' => 'rng-range-0-max31', 'seed' => 12345, 'min' => 0, 'max' => 2147483647, 'count' => 16],
    ['id' => 'rng-range-0-2pow31', 'seed' => 12345, 'min' => 0, 'max' => 2147483648, 'count' => 16],
    ['id' => 'rng-range-neg-wide32', 'seed' => 12345, 'min' => -2000000000, 'max' => 2000000000, 'count' => 16],
    ['id' => 'rng-range-0-u32max', 'seed' => 12345, 'min' => 0, 'max' => 4294967295, 'count' => 16],
    ['id' => 'rng-range-0-u32max-plus1', 'seed' => 12345, 'min' => 0, 'max' => 4294967296, 'count' => 16],
    ['id' => 'rng-range-64bit-pos', 'seed' => 12345, 'min' => 0, 'max' => 1000000000000, 'count' => 16],
    ['id' => 'rng-range-64bit-signed', 'seed' => 12345, 'min' => -62135597361, 'max' => FIXED_NOW, 'count' => 16],
    ['id' => 'rng-range-equal', 'seed' => 7, 'min' => 5, 'max' => 5, 'count' => 4],
];
foreach ($rangeSpecs as $spec) {
    mt_srand($spec['seed'], MT_RAND_MT19937);
    $vals = [];
    for ($i = 0; $i < $spec['count']; ++$i) {
        $vals[] = mt_rand($spec['min'], $spec['max']);
    }
    $rngCases[] = [
        'id' => $spec['id'],
        'ability' => 'rng.mt_rand_range',
        'seed' => $spec['seed'],
        'mode' => 'plain',
        'op' => 'range',
        'min' => $spec['min'],
        'max' => $spec['max'],
        'count' => $spec['count'],
        'expected' => $vals,
    ];
}

// =========================================================================
// 2. Generator modifiers & Core extensions
// =========================================================================
$modifierCases = [];

// unique()
$f = Factory::create('en_US');
$f->seed(42);
$uniqueDigits = [];
for ($i = 0; $i < 10; ++$i) {
    $uniqueDigits[] = $f->unique()->randomDigit();
}
$overflowed = false;
try {
    $f->unique()->randomDigit();
} catch (\OverflowException) {
    $overflowed = true;
}
$modifierCases[] = [
    'id' => 'modifier-unique-digits-and-overflow',
    'ability' => 'generator.unique',
    'locale' => 'en_US',
    'seed' => 42,
    'mode' => 'plain',
    'expected' => [
        'values' => $uniqueDigits,
        'overflow_on_11th' => $overflowed,
    ],
];

// unique(true) reset
$f = Factory::create('en_US');
$f->seed(42);
$first3 = [$f->unique()->randomDigit(), $f->unique()->randomDigit(), $f->unique()->randomDigit()];
$afterReset = [$f->unique(true)->randomDigit(), $f->unique()->randomDigit()];
$modifierCases[] = [
    'id' => 'modifier-unique-reset',
    'ability' => 'generator.unique',
    'locale' => 'en_US',
    'seed' => 42,
    'mode' => 'plain',
    'expected' => [
        'first3' => $first3,
        'after_reset' => $afterReset,
    ],
];

// optional()
$f = Factory::create('en_US');
$f->seed(101);
$optHalf = [];
for ($i = 0; $i < 12; ++$i) {
    $optHalf[] = $f->optional(0.5)->randomDigit();
}
$f->seed(101);
$optZero = $f->optional(0.0, -1)->randomDigit();
$f->seed(101);
$optOne = $f->optional(1.0, -1)->randomDigit();
$modifierCases[] = [
    'id' => 'modifier-optional-weights',
    'ability' => 'generator.optional',
    'locale' => 'en_US',
    'seed' => 101,
    'mode' => 'plain',
    'expected' => [
        'weight_0_5' => $optHalf,
        'weight_0_0_default' => $optZero,
        'weight_1_0' => $optOne,
    ],
];

// valid()
$f = Factory::create('en_US');
$f->seed(77);
$evens = [];
for ($i = 0; $i < 8; ++$i) {
    $evens[] = $f->valid(static fn (int $d): bool => $d % 2 === 0)->randomDigit();
}
$validOverflow = false;
try {
    $f->valid(static fn (int $d): bool => $d > 99, 25)->randomDigit();
} catch (\OverflowException) {
    $validOverflow = true;
}
$modifierCases[] = [
    'id' => 'modifier-valid-even-and-overflow',
    'ability' => 'generator.valid',
    'locale' => 'en_US',
    'seed' => 77,
    'mode' => 'plain',
    'expected' => [
        'evens' => $evens,
        'overflow_on_impossible' => $validOverflow,
    ],
];

// parse()
$f = Factory::create('en_US');
$f->seed(55);
$modifierCases[] = plainCase(
    'generator-parse-template',
    'generator.parse',
    'en_US',
    55,
    'parse',
    ['{{firstNameMale}} {{lastName}} from {{city}}'],
    $f->parse('{{firstNameMale}} {{lastName}} from {{city}}'),
);

// semver()
$f = Factory::create('en_US');
$f->seed(42);
$modifierCases[] = plainCase('version-semver-basic', 'version.semver', 'en_US', 42, 'semver', [false, false], $f->semver(false, false));
$f->seed(42);
$modifierCases[] = plainCase('version-semver-prerelease', 'version.semver', 'en_US', 42, 'semver', [true, false], $f->semver(true, false));

// =========================================================================
// 3. Base provider
// =========================================================================
$baseCases = [];
$baseSpecs = [
    ['base-random-digit', 'base.random_digit', 42, 'randomDigit', []],
    ['base-random-digit-not-null', 'base.random_digit_not_null', 42, 'randomDigitNotNull', []],
    ['base-random-digit-not-zero', 'base.random_digit_not_zero', 42, 'randomDigitNotZero', []],
    ['base-random-digit-not-5', 'base.random_digit_not', 42, 'randomDigitNot', [5]],
    ['base-random-number-default', 'base.random_number', 42, 'randomNumber', []],
    ['base-random-number-5-strict', 'base.random_number', 42, 'randomNumber', [5, true]],
    ['base-random-number-5-loose', 'base.random_number', 42, 'randomNumber', [5, false]],
    ['base-random-float-default', 'base.random_float', 42, 'randomFloat', []],
    ['base-random-float-2-10-20', 'base.random_float', 42, 'randomFloat', [2, 10, 20]],
    ['base-random-float-swapped', 'base.random_float', 42, 'randomFloat', [3, 50, 10]],
    ['base-number-between-default', 'base.number_between', 42, 'numberBetween', []],
    ['base-number-between-neg', 'base.number_between', 42, 'numberBetween', [-50, 50]],
    ['base-number-between-swapped', 'base.number_between', 42, 'numberBetween', [100, 10]],
    ['base-passthrough', 'base.passthrough', 42, 'passthrough', ['hello']],
    ['base-random-letter', 'base.random_letter', 42, 'randomLetter', []],
    ['base-random-ascii', 'base.random_ascii', 42, 'randomAscii', []],
    ['base-random-element', 'base.random_element', 42, 'randomElement', [['alpha', 'beta', 'gamma', 'delta']]],
    ['base-random-elements-unique', 'base.random_elements', 42, 'randomElements', [['a', 'b', 'c', 'd', 'e'], 3, false]],
    ['base-random-elements-dups', 'base.random_elements', 42, 'randomElements', [['a', 'b', 'c'], 5, true]],
    ['base-random-elements-random-count', 'base.random_elements', 42, 'randomElements', [['a', 'b', 'c', 'd'], null, false]],
    ['base-random-key', 'base.random_key', 42, 'randomKey', [['k1' => 1, 'k2' => 2, 'k3' => 3, 'k4' => 4]]],
    ['base-shuffle-array', 'base.shuffle', 42, 'shuffleArray', [['one', 'two', 'three', 'four', 'five']]],
    ['base-shuffle-string-utf8', 'base.shuffle', 42, 'shuffleString', ['café-über']],
    ['base-numerify', 'base.numerify', 42, 'numerify', ['INV-####-%%']],
    ['base-numerify-long', 'base.numerify', 42, 'numerify', ['CODE-############']],
    ['base-lexify', 'base.lexify', 42, 'lexify', ['id-????-??']],
    ['base-bothify', 'base.bothify', 42, 'bothify', ['##-??-****']],
    ['base-asciify', 'base.asciify', 42, 'asciify', ['pw-******']],
    ['base-regexify-class', 'base.regexify', 42, 'regexify', ['[A-Z]{3}-[0-9]{2,4}-(foo|bar)']],
    ['base-regexify-anchors-quantifiers', 'base.regexify', 42, 'regexify', ['/^[a-f]{4}\d{2}\w+$/']],
    ['base-to-lower', 'base.case', 42, 'toLower', ['ÜBER CAFÉ']],
    ['base-to-upper', 'base.case', 42, 'toUpper', ['über café']],
];
$f = Factory::create('en_US');
foreach ($baseSpecs as [$id, $ability, $seed, $method, $args]) {
    $f->seed($seed);
    $val = $f->format($method, $args);
    $baseCases[] = plainCase($id, $ability, 'en_US', $seed, $method, $args, $val);
}

// =========================================================================
// 4. Core Providers (non-PII plain outputs)
// =========================================================================
$coreCases = [];
$f = Factory::create('en_US');
FakerDateTime::setDefaultTimezone('UTC');

$coreSpecs = [
    // Lorem
    ['lorem-word', 'lorem.word', 42, 'word', []],
    ['lorem-words-array', 'lorem.words', 42, 'words', [4, false]],
    ['lorem-words-text', 'lorem.words', 42, 'words', [4, true]],
    ['lorem-sentence-variable', 'lorem.sentence', 42, 'sentence', [6, true]],
    ['lorem-sentence-fixed', 'lorem.sentence', 42, 'sentence', [6, false]],
    ['lorem-sentences-array', 'lorem.sentences', 42, 'sentences', [3, false]],
    ['lorem-sentences-text', 'lorem.sentences', 42, 'sentences', [3, true]],
    ['lorem-paragraph-variable', 'lorem.paragraph', 42, 'paragraph', [3, true]],
    ['lorem-paragraph-fixed', 'lorem.paragraph', 42, 'paragraph', [3, false]],
    ['lorem-paragraphs-array', 'lorem.paragraphs', 42, 'paragraphs', [2, false]],
    ['lorem-paragraphs-text', 'lorem.paragraphs', 42, 'paragraphs', [2, true]],
    ['lorem-text-short', 'lorem.text', 42, 'text', [20]],
    ['lorem-text-medium', 'lorem.text', 42, 'text', [80]],
    ['lorem-text-long', 'lorem.text', 42, 'text', [200]],
    // Color
    ['color-hex', 'color.hex', 42, 'hexColor', []],
    ['color-safe-hex', 'color.safe_hex', 42, 'safeHexColor', []],
    ['color-rgb-array', 'color.rgb', 42, 'rgbColorAsArray', []],
    ['color-rgb', 'color.rgb', 42, 'rgbColor', []],
    ['color-rgb-css', 'color.rgb', 42, 'rgbCssColor', []],
    ['color-rgba-css', 'color.rgba', 42, 'rgbaCssColor', []],
    ['color-safe-name', 'color.names', 42, 'safeColorName', []],
    ['color-name', 'color.names', 42, 'colorName', []],
    ['color-hsl', 'color.hsl', 42, 'hslColor', []],
    ['color-hsl-array', 'color.hsl', 42, 'hslColorAsArray', []],
    // DateTime (deterministic fixed max/bounds)
    ['datetime-unix-time', 'datetime.unix_time', 42, 'unixTime', [FIXED_NOW]],
    ['datetime-iso8601', 'datetime.iso8601', 42, 'iso8601', [FIXED_NOW]],
    ['datetime-date', 'datetime.date', 42, 'date', ['Y-m-d', FIXED_NOW]],
    ['datetime-time', 'datetime.time', 42, 'time', ['H:i:s', FIXED_NOW]],
    ['datetime-am-pm', 'datetime.parts', 42, 'amPm', [FIXED_NOW]],
    ['datetime-day-of-month', 'datetime.parts', 42, 'dayOfMonth', [FIXED_NOW]],
    ['datetime-day-of-week', 'datetime.parts', 42, 'dayOfWeek', [FIXED_NOW]],
    ['datetime-month', 'datetime.parts', 42, 'month', [FIXED_NOW]],
    ['datetime-month-name', 'datetime.parts', 42, 'monthName', [FIXED_NOW]],
    ['datetime-year', 'datetime.parts', 42, 'year', [FIXED_NOW]],
    ['datetime-century', 'datetime.century', 42, 'century', []],
    // File
    ['file-mime-type', 'file.mime_type', 42, 'mimeType', []],
    ['file-extension', 'file.extension', 42, 'fileExtension', []],
    // Uuid
    ['uuid-v3', 'uuid.uuid', 42, 'uuid', []],
    ['uuid-v3-seed-99', 'uuid.uuid', 99, 'uuid', []],
    // Barcode
    ['barcode-ean13', 'barcode.ean13', 42, 'ean13', []],
    ['barcode-ean8', 'barcode.ean8', 42, 'ean8', []],
    ['barcode-isbn10', 'barcode.isbn10', 42, 'isbn10', []],
    ['barcode-isbn13', 'barcode.isbn13', 42, 'isbn13', []],
    // Miscellaneous
    ['misc-boolean-50', 'misc.boolean', 42, 'boolean', [50]],
    ['misc-boolean-0', 'misc.boolean', 42, 'boolean', [0]],
    ['misc-boolean-100', 'misc.boolean', 42, 'boolean', [100]],
    ['misc-md5', 'misc.hashes', 42, 'md5', []],
    ['misc-sha1', 'misc.hashes', 42, 'sha1', []],
    ['misc-sha256', 'misc.hashes', 42, 'sha256', []],
    ['misc-locale', 'misc.codes', 42, 'locale', []],
    ['misc-country-code', 'misc.codes', 42, 'countryCode', []],
    ['misc-country-iso-alpha3', 'misc.codes', 42, 'countryISOAlpha3', []],
    ['misc-language-code', 'misc.codes', 42, 'languageCode', []],
    ['misc-currency-code', 'misc.codes', 42, 'currencyCode', []],
    ['misc-emoji', 'misc.emoji', 42, 'emoji', []],
    // Medical
    ['medical-blood-type', 'medical.blood', 42, 'bloodType', []],
    ['medical-blood-rh', 'medical.blood', 42, 'bloodRh', []],
    ['medical-blood-group', 'medical.blood', 42, 'bloodGroup', []],
    // Internet (non-PII domain/slug/url)
    ['internet-safe-email-domain', 'internet.domains', 42, 'safeEmailDomain', []],
    ['internet-free-email-domain', 'internet.domains', 42, 'freeEmailDomain', []],
    ['internet-tld', 'internet.domains', 42, 'tld', []],
    ['internet-domain-word', 'internet.domains', 42, 'domainWord', []],
    ['internet-domain-name', 'internet.domains', 42, 'domainName', []],
    ['internet-slug-variable', 'internet.slug', 42, 'slug', [6, true]],
    ['internet-slug-fixed', 'internet.slug', 42, 'slug', [4, false]],
    ['internet-url', 'internet.url', 42, 'url', []],
    // Payment (non-PII card vendor)
    ['payment-credit-card-type', 'payment.credit_card_type', 42, 'creditCardType', []],
    // UserAgent (all deterministic methods)
    ['ua-mac-processor', 'user_agent.tokens', 42, 'macProcessor', []],
    ['ua-linux-processor', 'user_agent.tokens', 42, 'linuxProcessor', []],
    ['ua-windows-platform', 'user_agent.tokens', 42, 'windowsPlatformToken', []],
    ['ua-mac-platform', 'user_agent.tokens', 42, 'macPlatformToken', []],
    ['ua-ios-mobile', 'user_agent.tokens', 42, 'iosMobileToken', []],
    ['ua-linux-platform', 'user_agent.tokens', 42, 'linuxPlatformToken', []],
    ['ua-chrome', 'user_agent.browsers', 42, 'chrome', []],
    ['ua-msedge', 'user_agent.browsers', 42, 'msedge', []],
    ['ua-safari', 'user_agent.browsers', 42, 'safari', []],
    ['ua-opera', 'user_agent.browsers', 42, 'opera', []],
    ['ua-ie', 'user_agent.browsers', 42, 'internetExplorer', []],
    // HtmlLorem
    ['html-lorem-default', 'html_lorem.random_html', 42, 'randomHtml', [2, 2]],
    ['html-lorem-depth3', 'html_lorem.random_html', 99, 'randomHtml', [3, 3]],
    // Image placeholder URLs (NO network calls)
    ['image-url-default', 'image.image_url', 42, 'imageUrl', []],
    ['image-url-custom', 'image.image_url', 42, 'imageUrl', [800, 600, 'cats', false, 'hello world', true, 'jpg']],
    ['image-url-jpeg-rand', 'image.image_url', 42, 'imageUrl', [320, 240, null, true, 'sample', false, 'jpeg']],
];

foreach ($coreSpecs as [$id, $ability, $seed, $method, $args]) {
    $f->seed($seed);
    $val = $f->format($method, $args);
    $coreCases[] = plainCase($id, $ability, 'en_US', $seed, $method, $args, $val);
}

// DateTime object-returning methods (store Unix timestamp + ISO8601 UTC string)
$f->seed(42);
$dt = $f->dateTime(FIXED_NOW, 'UTC');
$coreCases[] = plainCase('datetime-object', 'datetime.date_time', 'en_US', 42, 'dateTime', [FIXED_NOW, 'UTC'], [
    'timestamp' => $dt->getTimestamp(),
    'iso8601' => $dt->format(\DateTime::ISO8601),
]);

$f->seed(42);
$dtAd = $f->dateTimeAD(FIXED_NOW, 'UTC');
$coreCases[] = plainCase('datetime-ad', 'datetime.date_time_ad', 'en_US', 42, 'dateTimeAD', [FIXED_NOW, 'UTC'], [
    'timestamp' => $dtAd->getTimestamp(),
    'iso8601' => $dtAd->format(\DateTime::ISO8601),
]);

$f->seed(42);
$dtBetween = $f->dateTimeBetween('2020-01-01 00:00:00 UTC', '2023-01-01 00:00:00 UTC', 'UTC');
$coreCases[] = plainCase('datetime-between', 'datetime.date_time_between', 'en_US', 42, 'dateTimeBetween', ['2020-01-01 00:00:00 UTC', '2023-01-01 00:00:00 UTC', 'UTC'], [
    'timestamp' => $dtBetween->getTimestamp(),
    'iso8601' => $dtBetween->format(\DateTime::ISO8601),
]);

$f->seed(42);
$dtInterval = $f->dateTimeInInterval('2022-06-01 00:00:00 UTC', '+10 days', 'UTC');
$coreCases[] = plainCase('datetime-in-interval', 'datetime.date_time_in_interval', 'en_US', 42, 'dateTimeInInterval', ['2022-06-01 00:00:00 UTC', '+10 days', 'UTC'], [
    'timestamp' => $dtInterval->getTimestamp(),
    'iso8601' => $dtInterval->format(\DateTime::ISO8601),
]);

// Biased
$f->seed(42);
$coreCases[] = plainCase('biased-sqrt', 'biased.biased_number_between', 'en_US', 42, 'biasedNumberBetween', [0, 100, 'sqrt'], $f->biasedNumberBetween(0, 100, 'sqrt'));
$f->seed(42);
$coreCases[] = plainCase('biased-linear-low', 'biased.biased_number_between', 'en_US', 42, 'biasedNumberBetween', [0, 100, 'linearLow'], $f->biasedNumberBetween(0, 100, [Biased::class, 'linearLow']));
$f->seed(42);
$coreCases[] = plainCase('biased-linear-high', 'biased.biased_number_between', 'en_US', 42, 'biasedNumberBetween', [0, 100, 'linearHigh'], $f->biasedNumberBetween(0, 100, [Biased::class, 'linearHigh']));
$f->seed(42);
$coreCases[] = plainCase('biased-unbiased', 'biased.biased_number_between', 'en_US', 42, 'biasedNumberBetween', [0, 100, 'unbiased'], $f->biasedNumberBetween(0, 100, [Biased::class, 'unbiased']));

// DateTime timezone (country-specific is stable across tzdata versions)
$f->seed(42);
$coreCases[] = plainCase('datetime-timezone-nl', 'datetime.timezone', 'en_US', 42, 'timezone', ['NL'], $f->timezone('NL'));
$f->seed(42);
$coreCases[] = plainCase('datetime-timezone-be', 'datetime.timezone', 'en_US', 42, 'timezone', ['BE'], $f->timezone('BE'));

// =========================================================================
// 5. Personal-identifier formatters (STRICT SHA-256 ONLY — NEVER PLAINTEXT)
// =========================================================================
$piiCases = [];

$fEnUs = Factory::create('en_US');
// Payment: Credit Cards
$cardSpecs = [
    ['payment-cc-default', 'payment.credit_card_number', 42, null, false, '-', '/^\d{13,16}$/'],
    ['payment-cc-visa', 'payment.credit_card_number', 42, 'Visa', false, '-', '/^4\d{15}$/'],
    ['payment-cc-visa-retired', 'payment.credit_card_number', 42, 'Visa Retired', false, '-', '/^4\d{12}$/'],
    ['payment-cc-mastercard', 'payment.credit_card_number', 42, 'MasterCard', false, '-', '/^(?:5[1-5]|2[2-7])\d{14}$/'],
    ['payment-cc-amex', 'payment.credit_card_number', 42, 'American Express', false, '-', '/^3[47]\d{13}$/'],
    ['payment-cc-discover', 'payment.credit_card_number', 42, 'Discover Card', false, '-', '/^6011\d{12}$/'],
    ['payment-cc-jcb', 'payment.credit_card_number', 42, 'JCB', false, '-', '/^35(?:28|89)\d{12}$/'],
    ['payment-cc-visa-formatted', 'payment.credit_card_number', 42, 'Visa', true, '-', '/^\d{4}-\d{4}-\d{4}-\d{4}$/'],
    ['payment-cc-amex-spaced', 'payment.credit_card_number', 42, 'American Express', true, ' ', '/^\d{4} \d{4} \d{4} \d{3}$/'],
];
foreach ($cardSpecs as [$id, $ability, $seed, $type, $formatted, $sep, $pat]) {
    $fEnUs->seed($seed);
    $val = $fEnUs->creditCardNumber($type, $formatted, $sep);
    $piiCases[] = sha256Case($id, $ability, 'en_US', $seed, 'creditCardNumber', [$type, $formatted, $sep], $val, $pat, 'luhn');
}

// Payment: IBAN
$ibanSpecs = [
    ['payment-iban-random', 'payment.iban', 42, null, '', null, '/^[A-Z]{2}\d{2}[A-Z0-9]{11,30}$/'],
    ['payment-iban-nl', 'payment.iban', 42, 'NL', '', null, '/^NL\d{2}[A-Z]{4}\d{10}$/'],
    ['payment-iban-nl-prefix', 'payment.iban', 42, 'NL', 'ABNA', null, '/^NL\d{2}ABNA\d{10}$/'],
    ['payment-iban-be', 'payment.iban', 42, 'BE', '', null, '/^BE\d{14}$/'],
    ['payment-iban-fr', 'payment.iban', 42, 'FR', '', null, '/^FR\d{12}[A-Z0-9]{11}\d{2}$/'],
    ['payment-iban-de', 'payment.iban', 42, 'DE', '', null, '/^DE\d{20}$/'],
    ['payment-iban-gb', 'payment.iban', 42, 'GB', '', null, '/^GB\d{2}[A-Z]{4}\d{14}$/'],
];
foreach ($ibanSpecs as [$id, $ability, $seed, $cc, $prefix, $len, $pat]) {
    $fEnUs->seed($seed);
    $val = $fEnUs->iban($cc, $prefix, $len);
    $piiCases[] = sha256Case($id, $ability, 'en_US', $seed, 'iban', [$cc, $prefix, $len], $val, $pat, 'iban_mod97');
}

// Payment: SWIFT/BIC
foreach ([42, 99] as $seed) {
    $fEnUs->seed($seed);
    $val = $fEnUs->swiftBicNumber();
    $piiCases[] = sha256Case(
        "payment-swift-bic-seed-{$seed}",
        'payment.swift_bic',
        'en_US',
        $seed,
        'swiftBicNumber',
        [],
        $val,
        '/^[A-Z]{6}[0-9A-Z]{2}([0-9A-Z]{3})?$/',
    );
}

// Internet: personal/network identifiers (en_US + locale-specific Internet overrides)
$internetPiiSpecs = [
    ['internet-email-en-us', 'internet.email', 'en_US', 42, 'email', [], '/^[^@\s]+@[^@\s]+\.[^@\s]+$/'],
    ['internet-safe-email-en-us', 'internet.safe_email', 'en_US', 42, 'safeEmail', [], '/^[^@\s]+@example\.(com|org|net)$/'],
    ['internet-free-email-en-us', 'internet.free_email', 'en_US', 42, 'freeEmail', [], '/^[^@\s]+@[^@\s]+\.[^@\s]+$/'],
    ['internet-company-email-en-us', 'internet.company_email', 'en_US', 42, 'companyEmail', [], '/^[^@\s]+@[^@\s]+\.[^@\s]+$/'],
    ['internet-username-en-us', 'internet.user_name', 'en_US', 42, 'userName', [], '/^[a-z0-9_.]+$/'],
    ['internet-password-default', 'internet.password', 'en_US', 42, 'password', [6, 20], '/^[\x21-\x7e]{6,20}$/'],
    ['internet-ipv4', 'internet.ipv4', 'en_US', 42, 'ipv4', [], '/^(?:\d{1,3}\.){3}\d{1,3}$/'],
    ['internet-ipv4-seed-99', 'internet.ipv4', 'en_US', 99, 'ipv4', [], '/^(?:\d{1,3}\.){3}\d{1,3}$/'],
    ['internet-ipv6', 'internet.ipv6', 'en_US', 42, 'ipv6', [], '/^(?:[0-9a-f]{1,4}:){7}[0-9a-f]{1,4}$/'],
    ['internet-local-ipv4', 'internet.local_ipv4', 'en_US', 42, 'localIpv4', [], '/^(?:10\.\d{1,3}|172\.(?:1[6-9]|2\d|3[01])|192\.168)\.\d{1,3}\.\d{1,3}$/'],
    ['internet-mac-address', 'internet.mac_address', 'en_US', 42, 'macAddress', [], '/^(?:[0-9A-F]{2}:){5}[0-9A-F]{2}$/'],
    // Locale-specific email/username (exercises transliteration & locale freeEmailDomain/tld)
    ['internet-email-nl-nl', 'locale.nl_nl', 'nl_NL', 42, 'email', [], '/^[^@\s]+@[^@\s]+\.[^@\s]+$/'],
    ['internet-email-nl-be', 'locale.nl_be', 'nl_BE', 42, 'email', [], '/^[^@\s]+@[^@\s]+\.[^@\s]+$/'],
    ['internet-email-fr-be', 'locale.fr_be', 'fr_BE', 42, 'email', [], '/^[^@\s]+@[^@\s]+\.[^@\s]+$/'],
    ['internet-email-fr-fr', 'locale.fr_fr', 'fr_FR', 42, 'email', [], '/^[^@\s]+@[^@\s]+\.[^@\s]+$/'],
    ['internet-email-de-de', 'locale.de_de', 'de_DE', 42, 'email', [], '/^[^@\s]+@[^@\s]+\.[^@\s]+$/'],
    ['internet-email-en-gb', 'locale.en_gb', 'en_GB', 42, 'email', [], '/^[^@\s]+@[^@\s]+\.[^@\s]+$/'],
    ['internet-username-de-de', 'locale.de_de', 'de_DE', 123, 'userName', [], '/^[a-z0-9_.]+$/'],
    ['internet-username-fr-fr', 'locale.fr_fr', 'fr_FR', 123, 'userName', [], '/^[a-z0-9_.]+$/'],
];
foreach ($internetPiiSpecs as [$id, $ability, $locale, $seed, $method, $args, $pat]) {
    $gen = Factory::create($locale);
    $gen->seed($seed);
    $val = $gen->format($method, $args);
    $piiCases[] = sha256Case($id, $ability, $locale, $seed, $method, $args, $val, $pat);
}

// PhoneNumber (core + all 7 locales + locale extras)
$phoneSpecs = [
    ['phone-e164', 'phone.e164_phone_number', 'en_US', 42, 'e164PhoneNumber', [], '/^\+\d{8,15}$/', 'none'],
    ['phone-imei', 'phone.imei', 'en_US', 42, 'imei', [], '/^\d{15}$/', 'luhn'],
    ['phone-en-us', 'phone.phone_number', 'en_US', 42, 'phoneNumber', [], '/^[\d\s().+x-]+$/', 'none'],
    ['phone-en-us-toll-free', 'locale.en_us', 'en_US', 42, 'tollFreePhoneNumber', [], '/^[\d\s().-]+$/', 'none'],
    ['phone-en-us-ext', 'locale.en_us', 'en_US', 42, 'phoneNumberWithExtension', [], '/^[\d\s().+x-]+$/', 'none'],
    ['phone-en-us-area-code', 'locale.en_us', 'en_US', 42, 'areaCode', [], '/^[2-9]\d{2}$/', 'none'],
    ['phone-en-us-exchange-code', 'locale.en_us', 'en_US', 42, 'exchangeCode', [], '/^[2-9]\d{2}$/', 'none'],
    ['phone-en-gb', 'locale.en_gb', 'en_GB', 42, 'phoneNumber', [], '/^[\d\s()+]+$/', 'none'],
    ['phone-en-gb-mobile', 'locale.en_gb', 'en_GB', 42, 'mobileNumber', [], '/^[\d\s()+]+$/', 'none'],
    ['phone-nl-nl', 'locale.nl_nl', 'nl_NL', 42, 'phoneNumber', [], '/^[\d\s()+-]+$/', 'none'],
    ['phone-nl-be', 'locale.nl_be', 'nl_BE', 42, 'phoneNumber', [], '/^[\d\s()+\/-]+$/', 'none'],
    ['phone-fr-be', 'locale.fr_be', 'fr_BE', 42, 'phoneNumber', [], '/^[\d\s()+\/-]+$/', 'none'],
    ['phone-fr-fr', 'locale.fr_fr', 'fr_FR', 42, 'phoneNumber', [], '/^[\d\s().+-]+$/', 'none'],
    ['phone-fr-fr-mobile', 'locale.fr_fr', 'fr_FR', 42, 'mobileNumber', [], '/^[\d\s().+-]+$/', 'none'],
    ['phone-fr-fr-service', 'locale.fr_fr', 'fr_FR', 42, 'serviceNumber', [], '/^[\d\s().+-]+$/', 'none'],
    ['phone-de-de', 'locale.de_de', 'de_DE', 42, 'phoneNumber', [], '/^[\d\s()+\/-]+$/', 'none'],
    ['phone-de-de-toll-free', 'locale.de_de', 'de_DE', 42, 'tollFreePhoneNumber', [], '/^[\d\s()+\/-]+$/', 'none'],
    ['phone-de-de-mobile', 'locale.de_de', 'de_DE', 42, 'mobileNumber', [], '/^[\d\s()+\/-]+$/', 'none'],
    ['phone-de-de-area-code', 'locale.de_de', 'de_DE', 42, 'areaCode', [], '/^[2-9]\d{1,4}$/', 'none'],
];
foreach ($phoneSpecs as [$id, $ability, $locale, $seed, $method, $args, $pat, $chk]) {
    $gen = Factory::create($locale);
    $gen->seed($seed);
    $val = $gen->format($method, $args);
    $piiCases[] = sha256Case($id, $ability, $locale, $seed, $method, $args, $val, $pat, $chk);
}

// National IDs, VAT, Company numbers, Bank accounts across the 7 locales
$idSpecs = [
    ['id-en-us-ssn', 'locale.en_us', 'en_US', 42, 'ssn', [], '/^\d{3}-\d{2}-\d{4}$/', 'none'],
    ['id-en-us-ein', 'locale.en_us', 'en_US', 42, 'ein', [], '/^\d{2}-\d{7}$/', 'none'],
    ['id-en-us-bank-account', 'locale.en_us', 'en_US', 42, 'bankAccountNumber', [], '/^\d{5,17}$/', 'none'],
    ['id-en-us-bank-routing', 'locale.en_us', 'en_US', 42, 'bankRoutingNumber', [], '/^\d{9}$/', 'us_routing'],
    ['id-en-gb-nino', 'locale.en_gb', 'en_GB', 42, 'nino', [], '/^[A-CEGHJ-PR-TW-Z]{2}\d{6}[A-D]$/', 'none'],
    ['id-en-gb-vat-standard', 'locale.en_gb', 'en_GB', 42, 'vat', [null], '/^GB\d{3} \d{4} \d{2}$/', 'gb_vat_mod97'],
    ['id-en-gb-vat-branch', 'locale.en_gb', 'en_GB', 42, 'vat', ['branch'], '/^GB\d{3} \d{4} \d{2} \d{3}$/', 'gb_vat_mod97'],
    ['id-en-gb-vat-gov', 'locale.en_gb', 'en_GB', 42, 'vat', ['gov'], '/^GBGD\d{3}$/', 'gb_vat_mod97'],
    ['id-en-gb-vat-health', 'locale.en_gb', 'en_GB', 42, 'vat', ['health'], '/^GBHA\d{3}$/', 'gb_vat_mod97'],
    ['id-en-gb-bank-account', 'locale.en_gb', 'en_GB', 42, 'bankAccountNumber', [], '/^GB\d{2}[A-Z]{4}\d{14}$/', 'iban_mod97'],
    ['id-nl-nl-bsn', 'locale.nl_nl', 'nl_NL', 42, 'idNumber', [], '/^\d{9}$/', 'bsn_11'],
    ['id-nl-nl-bsn-seed-99', 'locale.nl_nl', 'nl_NL', 99, 'idNumber', [], '/^\d{9}$/', 'bsn_11'],
    ['id-nl-nl-vat', 'locale.nl_nl', 'nl_NL', 42, 'vat', [], '/^NL\d{9}B\d{2}$/', 'none'],
    ['id-nl-nl-btw', 'locale.nl_nl', 'nl_NL', 42, 'btw', [], '/^NL\d{9}B\d{2}$/', 'none'],
    ['id-nl-nl-bank-account', 'locale.nl_nl', 'nl_NL', 42, 'bankAccountNumber', [], '/^NL\d{2}[A-Z]{4}\d{10}$/', 'iban_mod97'],
    ['id-nl-be-vat-spaced', 'locale.nl_be', 'nl_BE', 42, 'vat', [true], '/^BE 0\d{9}$/', 'be_vat_mod97'],
    ['id-nl-be-vat-compact', 'locale.nl_be', 'nl_BE', 42, 'vat', [false], '/^BE0\d{9}$/', 'be_vat_mod97'],
    ['id-nl-be-bank-account', 'locale.nl_be', 'nl_BE', 42, 'bankAccountNumber', [], '/^BE\d{14}$/', 'iban_mod97'],
    ['id-fr-be-vat-spaced', 'locale.fr_be', 'fr_BE', 42, 'vat', [true], '/^BE 0\d{9}$/', 'none'],
    ['id-fr-be-vat-compact', 'locale.fr_be', 'fr_BE', 42, 'vat', [false], '/^BE0\d{9}$/', 'none'],
    ['id-fr-be-bank-account', 'locale.fr_be', 'fr_BE', 42, 'bankAccountNumber', [], '/^BE\d{14}$/', 'iban_mod97'],
    ['id-fr-fr-nir-any', 'locale.fr_fr', 'fr_FR', 42, 'nir', [null, false], '/^[12]\d{4}(?:\d{2}|2[AB])\d{8}$/', 'fr_nir_mod97'],
    ['id-fr-fr-nir-male-formatted', 'locale.fr_fr', 'fr_FR', 42, 'nir', ['male', true], '/^1 \d{2} \d{2} (?:\d{2}|2[AB]) \d{3} \d{3} \d{2}$/', 'fr_nir_mod97'],
    ['id-fr-fr-nir-female', 'locale.fr_fr', 'fr_FR', 42, 'nir', ['female', false], '/^2\d{4}(?:\d{2}|2[AB])\d{8}$/', 'fr_nir_mod97'],
    ['id-fr-fr-siren-formatted', 'locale.fr_fr', 'fr_FR', 42, 'siren', [true], '/^\d{3} \d{3} \d{3}$/', 'luhn'],
    ['id-fr-fr-siren-raw', 'locale.fr_fr', 'fr_FR', 42, 'siren', [false], '/^\d{9}$/', 'luhn'],
    ['id-fr-fr-siret-formatted', 'locale.fr_fr', 'fr_FR', 42, 'siret', [true], '/^\d{3} \d{3} \d{3} \d{5}$/', 'luhn'],
    ['id-fr-fr-siret-raw', 'locale.fr_fr', 'fr_FR', 42, 'siret', [false], '/^\d{14}$/', 'luhn'],
    ['id-fr-fr-vat-spaced', 'locale.fr_fr', 'fr_FR', 42, 'vat', [true], '/^FR \d{2} \d{3} \d{3} \d{3}$/', 'fr_vat_mod97'],
    ['id-fr-fr-vat-compact', 'locale.fr_fr', 'fr_FR', 42, 'vat', [false], '/^FR\d{11}$/', 'fr_vat_mod97'],
    ['id-fr-fr-bank-account', 'locale.fr_fr', 'fr_FR', 42, 'bankAccountNumber', [], '/^FR\d{12}[A-Z0-9]{11}\d{2}$/', 'iban_mod97'],
    ['id-de-de-bank-account', 'locale.de_de', 'de_DE', 42, 'bankAccountNumber', [], '/^DE\d{20}$/', 'iban_mod97'],
];
foreach ($idSpecs as [$id, $ability, $locale, $seed, $method, $args, $pat, $chk]) {
    $gen = Factory::create($locale);
    $gen->seed($seed);
    $val = $gen->format($method, $args);
    $piiCases[] = sha256Case($id, $ability, $locale, $seed, $method, $args, $val, $pat, $chk);
}

// Clock-dependent Belgian RRN: verify invariants in PHP now, record only invariants (no plaintext, no clock-bound hash)
foreach ([['id-nl-be-rrn-male', 'male', 1], ['id-nl-be-rrn-female', 'female', 0]] as [$id, $gender, $parity]) {
    $gen = Factory::create('nl_BE');
    $gen->seed(42);
    $rrn = $gen->rrn($gender);
    assertMatches('/^\d{11}$/', $rrn, $id);
    assertChecksum('be_rrn_mod97', $rrn, $id);
    $seq = (int) substr($rrn, 6, 3);
    if (($seq % 2) !== $parity) {
        throw new RuntimeException("Case {$id} failed gender sequence parity");
    }
    $piiCases[] = [
        'id' => $id,
        'ability' => 'locale.nl_be',
        'locale' => 'nl_BE',
        'seed' => 42,
        'method' => 'rrn',
        'args' => [$gender],
        'mode' => 'invariant',
        'length' => 11,
        'format_pattern' => '/^\d{11}$/',
        'checksum' => 'be_rrn_mod97',
        'gender_seq_parity' => $parity,
    ];
}

// =========================================================================
// 6. Scoped Locales (non-PII plain outputs for all 7 locales)
// =========================================================================
$localeCases = [];
$localeSpecs = [
    'en_US' => [
        ['person', 'name', [null]],
        ['person', 'name', ['male']],
        ['person', 'name', ['female']],
        ['person', 'firstName', [null]],
        ['person', 'firstNameMale', []],
        ['person', 'firstNameFemale', []],
        ['person', 'lastName', []],
        ['person', 'title', [null]],
        ['person', 'suffix', []],
        ['address', 'city', []],
        ['address', 'cityPrefix', []],
        ['address', 'citySuffix', []],
        ['address', 'streetName', []],
        ['address', 'streetSuffix', []],
        ['address', 'streetAddress', []],
        ['address', 'buildingNumber', []],
        ['address', 'secondaryAddress', []],
        ['address', 'postcode', []],
        ['address', 'state', []],
        ['address', 'stateAbbr', []],
        ['address', 'address', []],
        ['address', 'country', []],
        ['address', 'latitude', []],
        ['address', 'longitude', []],
        ['address', 'localCoordinates', []],
        ['company', 'company', []],
        ['company', 'companySuffix', []],
        ['company', 'jobTitle', []],
        ['company', 'catchPhrase', []],
        ['company', 'bs', []],
        ['text', 'realText', [160, 2]],
        ['text', 'realTextBetween', [100, 160, 2]],
    ],
    'en_GB' => [
        ['person', 'name', [null]],
        ['person', 'firstNameMale', []],
        ['person', 'firstNameFemale', []],
        ['person', 'lastName', []],
        ['address', 'city', []],
        ['address', 'streetName', []],
        ['address', 'streetAddress', []],
        ['address', 'secondaryAddress', []],
        ['address', 'county', []],
        ['address', 'postcode', []],
        ['address', 'address', []],
        ['company', 'company', []],
        ['company', 'companySuffix', []],
        ['company', 'jobTitle', []],
    ],
    'nl_NL' => [
        ['person', 'name', [null]],
        ['person', 'firstNameMale', []],
        ['person', 'firstNameFemale', []],
        ['person', 'lastName', []],
        ['person', 'title', [null]],
        ['person', 'prefix', []],
        ['person', 'suffix', []],
        ['address', 'city', []],
        ['address', 'cityName', []],
        ['address', 'streetName', []],
        ['address', 'streetAddress', []],
        ['address', 'buildingNumber', []],
        ['address', 'postcode', []],
        ['address', 'state', []],
        ['address', 'address', []],
        ['address', 'country', []],
        ['company', 'company', []],
        ['company', 'companySuffix', []],
        ['company', 'jobTitle', []],
        ['color', 'colorName', []],
        ['color', 'safeColorName', []],
        ['text', 'realText', [160, 2]],
    ],
    'nl_BE' => [
        ['person', 'name', [null]],
        ['person', 'firstNameMale', []],
        ['person', 'firstNameFemale', []],
        ['person', 'lastName', []],
        ['address', 'city', []],
        ['address', 'cityName', []],
        ['address', 'streetName', []],
        ['address', 'streetAddress', []],
        ['address', 'postcode', []],
        ['address', 'state', []],
        ['address', 'address', []],
        ['company', 'company', []],
        ['company', 'companySuffix', []],
        ['text', 'realText', [160, 2]],
    ],
    'fr_BE' => [
        ['person', 'name', [null]],
        ['person', 'firstNameMale', []],
        ['person', 'firstNameFemale', []],
        ['person', 'lastName', []],
        ['address', 'city', []],
        ['address', 'cityName', []],
        ['address', 'streetName', []],
        ['address', 'streetAddress', []],
        ['address', 'postcode', []],
        ['address', 'province', []],
        ['address', 'address', []],
        ['company', 'company', []],
        ['company', 'companySuffix', []],
        ['company', 'catchPhrase', []],
        ['color', 'colorName', []],
        ['color', 'safeColorName', []],
    ],
    'fr_FR' => [
        ['person', 'name', [null]],
        ['person', 'firstNameMale', []],
        ['person', 'firstNameFemale', []],
        ['person', 'lastName', []],
        ['person', 'prefix', []],
        ['address', 'city', []],
        ['address', 'streetPrefix', []],
        ['address', 'streetName', []],
        ['address', 'streetAddress', []],
        ['address', 'secondaryAddress', []],
        ['address', 'postcode', []],
        ['address', 'region', []],
        ['address', 'department', []],
        ['address', 'departmentName', []],
        ['address', 'departmentNumber', []],
        ['address', 'address', []],
        ['address', 'country', []],
        ['company', 'company', []],
        ['company', 'companySuffix', []],
        ['company', 'jobTitle', []],
        ['company', 'catchPhrase', []],
        ['color', 'colorName', []],
        ['color', 'safeColorName', []],
        ['text', 'realText', [160, 2]],
    ],
    'de_DE' => [
        ['person', 'name', [null]],
        ['person', 'firstNameMale', []],
        ['person', 'firstNameFemale', []],
        ['person', 'lastName', []],
        ['person', 'title', [null]],
        ['person', 'suffix', []],
        ['address', 'city', []],
        ['address', 'cityName', []],
        ['address', 'streetSuffixShort', []],
        ['address', 'streetSuffixLong', []],
        ['address', 'streetName', []],
        ['address', 'buildingNumber', []],
        ['address', 'streetAddress', []],
        ['address', 'postcode', []],
        ['address', 'state', []],
        ['address', 'address', []],
        ['address', 'country', []],
        ['company', 'company', []],
        ['company', 'companySuffix', []],
        ['company', 'jobTitle', []],
        ['payment', 'bank', []],
        ['text', 'realText', [160, 2]],
    ],
];

foreach ($localeSpecs as $locale => $entries) {
    $gen = Factory::create($locale);
    $slugLoc = strtolower(str_replace('_', '-', $locale));
    foreach ($entries as [$group, $method, $args]) {
        $seed = 42;
        $gen->seed($seed);
        $val = $gen->format($method, $args);
        $argSuffix = '';
        if (!empty($args) && $args[0] !== null) {
            $argSuffix = '-' . strtolower((string) $args[0]);
        }
        $id = "{$slugLoc}-{$group}-" . strtolower(preg_replace('/([a-z])([A-Z])/', '$1-$2', $method)) . $argSuffix;
        $ability = "locale." . strtolower($locale);
        $localeCases[] = plainCase($id, $ability, $locale, $seed, $method, $args, $val);
    }
}

// =========================================================================
// Write fixture files and manifest
// =========================================================================
$files = [
    'rng.json' => ['format_version' => 1, 'cases' => $rngCases],
    'modifiers.json' => ['format_version' => 1, 'cases' => $modifierCases],
    'base.json' => ['format_version' => 1, 'cases' => $baseCases],
    'core-providers.json' => ['format_version' => 1, 'cases' => $coreCases],
    'personal-identifiers.json' => ['format_version' => 1, 'cases' => $piiCases],
    'locales.json' => ['format_version' => 1, 'cases' => $localeCases],
];

$totalCount = 0;
foreach ($files as $name => $payload) {
    $totalCount += count($payload['cases']);
    writeJson($name, $payload);
}

$manifest = [
    'format_version' => 1,
    'generator' => 'conformance/php/generate.php',
    'php' => PHP_VERSION,
    'packages' => [
        'fakerphp/faker' => InstalledVersions::getPrettyVersion('fakerphp/faker'),
        'psr/container' => InstalledVersions::getPrettyVersion('psr/container'),
        'symfony/deprecation-contracts' => InstalledVersions::getPrettyVersion('symfony/deprecation-contracts'),
    ],
    'extensions' => [
        'dom' => extension_loaded('dom'),
        'intl' => extension_loaded('intl'),
        'mbstring' => extension_loaded('mbstring'),
    ],
    'timezone' => date_default_timezone_get(),
    'fixed_now' => FIXED_NOW,
    'synthetic_data_policy' => 'sha256_only_for_personal_identifiers',
    'case_count' => $totalCount,
    'files' => array_keys($files),
];
writeJson('manifest.json', $manifest);

fwrite(STDOUT, "Generated {$totalCount} conformance cases across " . count($files) . " fixture files.\n");
