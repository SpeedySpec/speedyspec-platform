<?php
// Records WordPress's WP_HTML_Decoder::attribute_starts_with() over WordPress's own test data, as
// tests/data/attribute-starts-with.json. Run: php record-attribute-starts-with.php <wp-includes of the pinned release> <wpHtmlDecoder.php>
[$_, $rc2, $test] = $argv;
abstract class WP_UnitTestCase {}
require "$rc2/class-wp-token-map.php";
require "$rc2/html-api/html5-named-character-references.php";
require "$rc2/html-api/class-wp-html-decoder.php";
require $test;
$cases = [];
foreach ( Tests_HtmlApi_WpHtmlDecoder::data_case_variants_of_attribute_prefixes() as $name => [ $v, $s ] ) {
	$cases[] = [ 'haystack' => bin2hex( $v ), 'search' => bin2hex( $s ), 'insensitive' => true ];
}
foreach ( Tests_HtmlApi_WpHtmlDecoder::data_attribute_starts_with_search_string_boundaries() as $name => [ $v, $s, $c, $m ] ) {
	$cases[] = [ 'haystack' => bin2hex( $v ), 'search' => bin2hex( $s ), 'insensitive' => 'ascii-case-insensitive' === $c ];
}
// Each case both ways, so case sensitivity is covered for every input.
$out = [];
foreach ( $cases as $c ) {
	foreach ( [ true, false ] as $insensitive ) {
		$c['insensitive'] = $insensitive;
		$c['expected'] = WP_HTML_Decoder::attribute_starts_with( hex2bin( $c['haystack'] ), hex2bin( $c['search'] ), $insensitive ? 'ascii-case-insensitive' : 'case-sensitive' );
		$out[] = $c;
	}
}
echo json_encode( [ 'source' => 'WordPress 7.2-RC2 WP_HTML_Decoder over wordpress-develop bfc50083 tests/phpunit/tests/html-api/wpHtmlDecoder.php data providers', 'cases' => $out ], JSON_PRETTY_PRINT ), "\n";
