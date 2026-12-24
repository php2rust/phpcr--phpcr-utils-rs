<?php
// Records what phpcr/phpcr-utils answers for tests/vectors.rs. The query
// object model and the node type templates are the ones of
// jackalope/jackalope: phpcr-utils has only their interfaces.

require __DIR__.'/lib/typed.php';
require '/opt/oracle/vendor/autoload.php';

const SOURCES = [
    '/work/upstream/phpcr/phpcr/src/',
    '/work/upstream/phpcr/phpcr-utils/src/',
    '/work/upstream/jackalope/jackalope/src/',
];

spl_autoload_register(static function (string $class): void {
    foreach (SOURCES as $source) {
        $file = $source.str_replace('\\', '/', $class).'.php';
        if (is_file($file)) {
            require $file;

            return;
        }
    }
});

// The converter makes dates in the default time zone.
date_default_timezone_set('UTC');
error_reporting(\E_ALL & ~\E_WARNING & ~\E_DEPRECATED & ~\E_NOTICE);

use Jackalope\Factory;
use Jackalope\NodeType\NodeTypeManager;
use Jackalope\Query\QOM\QueryObjectModelFactory;
use PHPCR\ItemVisitorInterface;
use PHPCR\NamespaceRegistryInterface;
use PHPCR\NodeInterface;
use PHPCR\PropertyInterface;
use PHPCR\PropertyType;
use PHPCR\Util\CND\Parser\CndParser;
use PHPCR\Util\CND\Reader\BufferReader;
use PHPCR\Util\CND\Scanner\Context\DefaultScannerContext;
use PHPCR\Util\CND\Scanner\GenericScanner;
use PHPCR\Util\CND\Writer\CndWriter;
use PHPCR\Util\Console\Command;
use PHPCR\Util\Console\Helper\PhpcrConsoleDumperHelper;
use PHPCR\Util\NodeHelper;
use PHPCR\Util\PathHelper;
use PHPCR\Util\QOM\QomToSql1QueryConverter;
use PHPCR\Util\QOM\QomToSql2QueryConverter;
use PHPCR\Util\QOM\Sql1Generator;
use PHPCR\Util\QOM\Sql2Generator;
use PHPCR\Util\QOM\Sql2Scanner;
use PHPCR\Util\QOM\Sql2ToQomQueryConverter;
use PHPCR\Util\TraversingItemVisitor;
use PHPCR\Util\UUIDHelper;
use PHPCR\Util\ValueConverter;
use PHPUnit\Framework\TestCase;
use Symfony\Component\Console\Output\BufferedOutput;

$out = [];

// Paths.
$paths = [
    '/', '', '//', '/a', 'a', '/a/', '/a/b', '/a//b', '/a/./b', '/a/../b', '/..', '/../..', '/a/b/../../..', '../a', './a',
    'a/b', '/a[2]', '/a[2]/b', '/a[2]/b[3]', '/a[x]', '/jcr:a/nt:b', '/x:a/y:b/x:c', '/:a', '/a:', '/a:b:c', '/a b', "/a\n",
    '/a|b', '/a*b', '/{http://x}a', '/.a', '/a.', '/...', '/été', '/a[0]', '/a[', '/a]', '/a/b/c/d', 'a[2]', '../', '.', '..',
];
foreach ($paths as $path) {
    foreach ([false, true] as $destination) {
        foreach ([[], ['jcr', 'nt']] as $prefixes) {
            $out['valid_absolute_path'][] = [$path, $destination, $prefixes, typed_call(static fn () => PathHelper::assertValidAbsolutePath($path, $destination, true, $prefixes))];
        }
        $out['valid_absolute_path_no_throw'][] = [$path, $destination, typed_call(static fn () => PathHelper::assertValidAbsolutePath($path, $destination, false))];
        $out['normalize_path'][] = [$path, $destination, typed_call(static fn () => PathHelper::normalizePath($path, $destination))];
        $out['normalize_path_no_throw'][] = [$path, $destination, typed_call(static fn () => PathHelper::normalizePath($path, $destination, false))];
    }
    foreach (['/', '/a', '/a/b', 'a', '/a/'] as $context) {
        $out['absolutize_path'][] = [$path, $context, typed_call(static fn () => PathHelper::absolutizePath($path, $context))];
        $out['relativize_path'][] = [$path, $context, typed_call(static fn () => PathHelper::relativizePath($path, $context))];
    }
    $out['valid_local_name'][] = [$path, typed_call(static fn () => PathHelper::assertValidLocalName($path))];
    $out['parent_path'][] = [$path, typed_call(static fn () => PathHelper::getParentPath($path))];
    $out['node_name'][] = [$path, typed_call(static fn () => PathHelper::getNodeName($path))];
    $out['local_node_name'][] = [$path, typed_call(static fn () => PathHelper::getLocalNodeName($path))];
    $out['path_depth'][] = [$path, typed_call(static fn () => PathHelper::getPathDepth($path))];
}

foreach ([
    '550e8400-e29b-41d4-a716-446655440000', '550E8400-E29B-41D4-A716-446655440000', '550e8400-e29b-41d4-a716-44665544000',
    '550e8400-e29b-41d4-a716-4466554400000', '550e8400e29b41d4a716446655440000', "550e8400-e29b-41d4-a716-446655440000\n",
    'g50e8400-e29b-41d4-a716-446655440000', '',
] as $id) {
    $out['is_uuid'][] = [$id, typed_call(static fn () => UUIDHelper::isUUID($id))];
}

// The order of nodes.
$orders = [
    [['one', 'two', 'three', 'four'], ['one', 'two', 'four', 'three']], [['a', 'b', 'c'], ['c', 'a', 'b']], [['a', 'b', 'c'], ['a', 'b', 'c']],
    [['a', 'b', 'c'], ['b', 'c']], [['a', 'b', 'c', 'd', 'e'], ['e', 'b', 'd', 'a', 'c']], [['a'], ['a']], [['a', 'b'], ['b', 'a']],
];
foreach ($orders as [$old, $new]) {
    $out['calculate_order_before'][] = [$old, $new, typed_call(static fn () => NodeHelper::calculateOrderBefore($old, $new))];
}
foreach ([['a', 'c'], ['c', 'a'], ['a', null], ['a', 'b'], ['b', 'b'], ['x', 'a'], ['a', 'x'], ['c', null]] as [$name, $before]) {
    $out['order_before_array'][] = [$name, $before, typed_call(static fn () => array_values(NodeHelper::orderBeforeArray($name, $before, ['a', 'b', 'c'])))];
}

// Values.
function plain(mixed $value): mixed
{
    return match (true) {
        is_array($value) => array_map(plain(...), $value),
        is_resource($value) => 'stream: '.stream_get_contents($value),
        $value instanceof DateTimeInterface => 'date: '.$value->format('Y-m-d\TH:i:s.uP'),
        default => $value,
    };
}
$converter = new ValueConverter();
$types = [
    PropertyType::UNDEFINED, PropertyType::STRING, PropertyType::BINARY, PropertyType::LONG, PropertyType::DOUBLE, PropertyType::DATE,
    PropertyType::BOOLEAN, PropertyType::NAME, PropertyType::PATH, PropertyType::REFERENCE, PropertyType::WEAKREFERENCE, PropertyType::URI,
    PropertyType::DECIMAL, 99,
];
$values = [
    '', 'test', '0', '12', '12.5', '-7', '1e3', ' 5', 'false', 'true', '/a/b', 'a/b', 'jcr:a', 'http://example.com/a?b=c', 'example.com', 'urn:x:y',
    '2012-10-10', '17.12.2010 GMT', '17.12.2010  GMT', '20.12.2012', '2011-12-23T10:11:12.345+02:00', '2011-12-23T10:11:12.345678Z', '123.4560',
    '550e8400-e29b-41d4-a716-446655440000', 0, 1, -5, 1234567890, 1.0, 1.5, -0.0, 1e25, 1.0E-7, 0.1, true, false, null, [], ['a', 'b'], ['1', 2, true], [null, 'a'],
    ['k' => '1', 'l' => '2'],
];
foreach ($values as $value) {
    foreach ($types as $source) {
        foreach ($types as $target) {
            $out['convert_type'][] = [typed_value($value), $target, $source, typed_call(static fn () => plain($converter->convertType($value, $target, $source)))];
        }
    }
    $out['determine_type'][] = [typed_value($value), typed_call(static fn () => $converter->determineType($value))];
}

// CND. A quoted text that does not end is not here: the scanner of PHP
// then runs without end.
$scan = static function (string $text): array {
    $queue = (new GenericScanner(new DefaultScannerContext()))->scan(new BufferReader($text));
    $tokens = [];
    foreach ($queue as $token) {
        $tokens[] = [$token->getType(), $token->getData(), $token->getLine(), $token->getRow()];
    }

    return $tokens;
};
foreach ([
    '', 'a', " \t a\r\nb", "/* x */ a // y\nb", '/* x **/ */ b', '/* x', 'a_b-c 12 a1 1a', "a\n\n\nb", '[a:b] > c, d', '<x=\'y\'>',
    '/ * a', '///', 'é', "a /* b\n c */ d", '"x" \'y\'', "'a\nb' c", '# a', '- a (STRING) = \'x\'', '{a}', 'a.b', "\0a",
] as $text) {
    $out['cnd_scanner'][] = [$text, typed_call(static fn () => $scan($text))];
}

$factory = new Factory();
$types = (new ReflectionClass(NodeTypeManager::class))->newInstanceWithoutConstructor();
(new ReflectionProperty(NodeTypeManager::class, 'factory'))->setValue($types, $factory);
$registry = new class implements NamespaceRegistryInterface, IteratorAggregate {
    public function registerNamespace($prefix, $uri): void {}
    public function unregisterNamespaceByURI($uri): void {}
    public function getPrefixes(): array { return []; }
    public function getNamespaces(): array { return []; }
    public function getURIs(): array { return []; }
    public function getURI($prefix): string { return "http://$prefix"; }
    public function getPrefix($uri): string { return $uri; }
    public function getIterator(): Iterator { return new ArrayIterator([]); }
};
$item = static fn ($definition) => [
    $definition->getName(), $definition->isAutoCreated(), $definition->isMandatory(), $definition->getOnParentVersion(), $definition->isProtected(),
];
$cnd = static function (string $text) use ($types, $registry, $item): array {
    $result = (new CndParser($types))->parseString($text);
    $definitions = [];
    foreach ($result['nodeTypes'] as $name => $type) {
        $definitions[$name] = [
            $type->getName(), $type->getDeclaredSupertypeNames(), $type->isAbstract(), $type->isMixin(), $type->hasOrderableChildNodes(),
            $type->isQueryable(), $type->getPrimaryItemName(),
            array_map(static fn ($p) => [...$item($p), $p->getRequiredType(), $p->getValueConstraints(), $p->getDefaultValues(), $p->isMultiple(), $p->getAvailableQueryOperators(), $p->isFullTextSearchable(), $p->isQueryOrderable()], $type->getDeclaredPropertyDefinitions() ?? []),
            array_map(static fn ($c) => [...$item($c), $c->getRequiredPrimaryTypeNames(), $c->getDefaultPrimaryTypeName(), $c->allowsSameNameSiblings()], $type->getDeclaredChildNodeDefinitions() ?? []),
        ];
    }

    return [$result['namespaces'], $definitions, (new CndWriter($registry))->writeString($result['nodeTypes'])];
};
$all = <<<'EOT'
    <ns = 'http://namespace.com/ns'>
    <ex = 'http://namespace.com/ex'>
    // A comment
    [ns:NodeType] > ns:ParentType1, ns:ParentType2
    orderable mixin abstract noquery
    primaryitem ex:property
    - ex:property (STRING)
    = 'default1' , 'default2'
    mandatory autocreated protected multiple VERSION
    nofulltext noqueryorder
    < 'constraint1', 'constraint2'
    /* another one */
    + ns:node (ns:reqType1, ns:reqType2)
    = ns:defaultType
    mandatory autocreated protected VERSION sns
    EOT;
foreach ([
    '', $all, '[a]', '[a] > b', '[a] o m abs nq', '[a] ord mix a query', '[a] ! b', '[a] ! ?', '[a] primaryitem ?', '[a] > ?', '[a] o ?', '[a] q',
    "[a]\n- b", "[a]\n- *", "[a]\n- b (LONG)", "[a]\n- b (long)", "[a]\n- b (Long)", "[a]\n- b (*)", "[a]\n- b (?)", "[a]\n- b (FOO)", "[a]\n- b (UNDEFINED)",
    "[a]\n- b (WEAKREFERENCE) = 'x'", "[a]\n- b = ?", "[a]\n- b = 1", "[a]\n- b = true", "[a]\n- b (STRING) = 'it''s'", "[a]\n- b (STRING) = \"x\"",
    "[a]\n- b *", "[a]\n- b mul", "[a]\n- b m a p", "[a]\n- b man aut pro", "[a]\n- b ?", "[a]\n- b man?", "[a]\n- b COPY", "[a]\n- b version", "[a]\n- b Version", "[a]\n- b OPV?", "[a]\n- b ABORT IGNORE",
    "[a]\n- b qop '=, <>'", "[a]\n- b queryops '='", "[a]\n- b nof nqord", "[a]\n- b !", "[a]\n- b pri", "[a]\n- b primary m", "[a]\n- b < 'x'", "[a]\n- b < 'x', 'y'", "[a]\n- b < ?", "[a]\n- b <", "[a]\n- b =",
    "[a]\n- b (STRING) = 'x' m < 'y'", "[a]\n- b < 'y' m", "[a]\n- b foo", "[a]\n- b m\n- c a\n+ d", "[a]\n+ d (e)", "[a]\n+ d (e, f)", "[a]\n+ d (?)", "[a]\n+ d ()", "[a]\n+ d = e", "[a]\n+ d = ?", "[a]\n+ * (e) = e *",
    "[a]\n+ d (e) = e sns", "[a]\n+ d (e) multiple", "[a]\n+ d (e) !", "[a]\n+ d (e) ! m", "[a]\n+ d (e) man aut pro ABORT sns", "[a]\n+ d ?", "[a]\n+ x:d (x:e) = x:e", "[a]\n[b]", "[a]\n[a] > b", "['a']", "['a b'] > 'c d'",
    "['a:b']\n- 'c:d'", '[x:a:b]', '[a', '[]', 'a', '[a] foo', '[a] > ', '[a] > b,', '[a] b c', "<a='b'>", "<a='b'> <a='c'>", "<a=b>", "<'a'='b'>", '<a>', "<a='b'", '<', "[a-b] > c_d", "[a.b]", "[a]\n- b.c", "[a1]\n- 2b",
    "/* x **/ */ [a]", "// x\n[a]", "[a] // x\n- b // y\n", "[a]\n- jcr:data (BINARY) mandatory\n- jcr:x (undefined) *\n+ * (nt:base) = nt:unstructured sns VERSION",
    "[a]\n- b (NAME) = 'c:d' a", "[a]\n- b (DOUBLE) < '[1,5]'", "[a]\n- b (BOOLEAN) = 'false'", "[a] mixin\nquery\nprimaryitem b\n- b", "[a] nq q",
] as $text) {
    $out['cnd'][] = [$text, typed_call(static fn () => $cnd($text))];
}

// Queries.
foreach ([
    'SELECT * FROM [a] AS b', "a = 'b c' AND d='e'", 'a.[b]', 'a[b]', '[a b]', "['a']", '["a b"]', "'[x]'", "'a''b'", "'a'''", '"a\\"b"', 'a<=b>=c<>d', 'a < = b', 'a,b(c)d', '  a   b  ', '', ' ',
    "a\nb\tc", '$x = y', "[a]='b'", "a='b", 'a="b', '[a', 'a]', "x LIKE '%y%'", '-5', '1.5', "'é'", 'a.b.c', '*', 'a . b', '[jcr:title]', "''", "a=''", "a='' AND b=''",
] as $text) {
    $out['sql2_scanner'][] = [$text, typed_call(static function () use ($text) {
        $scanner = new Sql2Scanner($text);
        $tokens = [];
        while ('' !== $token = $scanner->fetchNextToken()) {
            $tokens[] = $token;
        }

        return $tokens;
    })];
}
$qom = new QueryObjectModelFactory($factory);
$names = ['nt:base', 'nt:unstructured'];
foreach ([
    'SELECT * FROM [nt:base]', 'SELECT * FROM nt:base', 'SELECT * FROM [nt:base] AS b', 'select * from [nt:base] as b', 'SELECT b.* FROM [nt:base] AS b', 'SELECT a FROM [nt:base]', 'SELECT a, b FROM [nt:base]',
    'SELECT [a] AS [x] FROM [nt:base]', 'SELECT b.a FROM [nt:base] AS b', 'SELECT b.[jcr:a] AS x FROM [nt:base] AS b', 'SELECT b.a AS x, b.c FROM [nt:base] AS b', 'SELECT x.a FROM [nt:base] AS b', 'SELECT * FROM',
    'SELECT * FROM [nt:base] WHERE a', 'SELECT * FROM [nt:base] ORDER a', 'SELECT * FROM [nt:base] FOO', '', 'SELECT *', 'FROM [nt:base]', 'FROM [nt:base] SELECT *',
    "SELECT * FROM [nt:base] WHERE a = 'b'", "SELECT * FROM [nt:base] WHERE [jcr:a] = 'b'", "SELECT * FROM [nt:base] AS b WHERE b.a = 'b'", "SELECT * FROM [nt:base] AS b WHERE b.[a] <> 'b'", "SELECT * FROM [nt:base] WHERE a != 'b'",
    "SELECT * FROM [nt:base] WHERE a < 'b'", "SELECT * FROM [nt:base] WHERE a <= 'b'", "SELECT * FROM [nt:base] WHERE a > 'b'", "SELECT * FROM [nt:base] WHERE a >= 'b'", "SELECT * FROM [nt:base] WHERE a LIKE '%b'", "SELECT * FROM [nt:base] WHERE a like 'b'",
    'SELECT * FROM [nt:base] WHERE a = 5', 'SELECT * FROM [nt:base] WHERE a = -5', 'SELECT * FROM [nt:base] WHERE a = 1.5', 'SELECT * FROM [nt:base] WHERE a = true', "SELECT * FROM [nt:base] WHERE a = 'true'", "SELECT * FROM [nt:base] WHERE a = '5'",
    "SELECT * FROM [nt:base] WHERE a = '2012-10-10'", "SELECT * FROM [nt:base] WHERE a = '2012-10-10 11:12:13'", "SELECT * FROM [nt:base] WHERE a = '2012-13-40'", "SELECT * FROM [nt:base] WHERE a = '2012-10-10 11:12:1'",
    "SELECT * FROM [nt:base] WHERE a = CAST('5' AS LONG)", "SELECT * FROM [nt:base] WHERE a = CAST('5.5' AS DOUBLE)", "SELECT * FROM [nt:base] WHERE a = CAST('true' AS BOOLEAN)", "SELECT * FROM [nt:base] WHERE a = CAST('false' AS BOOLEAN)", "SELECT * FROM [nt:base] WHERE a = CAST('2011-12-23T00:00:00.000+00:00' AS DATE)",
    "SELECT * FROM [nt:base] WHERE a = CAST('x' AS FOO)", "SELECT * FROM [nt:base] WHERE a = CAST('x' LONG)", "SELECT * FROM [nt:base] WHERE a = CAST('5' AS long)", "SELECT * FROM [nt:base] WHERE a = CAST('5' AS STRING)", 'SELECT * FROM [nt:base] WHERE a = $b', 'SELECT * FROM [nt:base] WHERE $b = a',
    "SELECT * FROM [nt:base] WHERE a = 'it''s'", "SELECT * FROM [nt:base] WHERE a = \"b\"", "SELECT * FROM [nt:base] WHERE a = 'b' AND c = 'd'", "SELECT * FROM [nt:base] WHERE a = 'b' OR c = 'd' AND e = 'f'", "SELECT * FROM [nt:base] WHERE (a = 'b' OR c = 'd') AND e = 'f'",
    "SELECT * FROM [nt:base] WHERE a = 'b' AND c = 'd' OR e = 'f'", "SELECT * FROM [nt:base] WHERE NOT a = 'b'", "SELECT * FROM [nt:base] WHERE NOT a = 'b' AND c = 'd'", "SELECT * FROM [nt:base] WHERE NOT (a = 'b' AND c = 'd')", "SELECT * FROM [nt:base] WHERE a = 'b' AND NOT c = 'd' OR e = 'f'", "SELECT * FROM [nt:base] WHERE ((a = 'b'))",
    'SELECT * FROM [nt:base] WHERE a IS NOT NULL', 'SELECT * FROM [nt:base] WHERE a IS NULL', 'SELECT * FROM [nt:base] AS b WHERE b.a IS NOT NULL', 'SELECT * FROM [nt:base] WHERE a IS FOO', "SELECT * FROM [nt:base] WHERE CONTAINS(a, 'b')", "SELECT * FROM [nt:base] WHERE CONTAINS(*, 'b')", "SELECT * FROM [nt:base] AS b WHERE CONTAINS(b.*, 'c')",
    "SELECT * FROM [nt:base] AS b WHERE CONTAINS(b.a, 'c')", "SELECT * FROM [nt:base] AS b WHERE contains(b.a, 'c d')", "SELECT * FROM [nt:base] WHERE CONTAINS(a 'b')", "SELECT * FROM [nt:base] WHERE ISSAMENODE('/a')", "SELECT * FROM [nt:base] WHERE ISSAMENODE([/a])", "SELECT * FROM [nt:base] AS b WHERE ISSAMENODE(b, ['/a b'])", "SELECT * FROM [nt:base] AS b WHERE ISCHILDNODE(b, '/a')",
    "SELECT * FROM [nt:base] WHERE ISCHILDNODE('/a')", "SELECT * FROM [nt:base] WHERE ISDESCENDANTNODE('/')", "SELECT * FROM [nt:base] AS b WHERE ISDESCENDANTNODE(b, '/a')", "SELECT * FROM [nt:base] WHERE ISDESCENDANTNODE(/a/b)", "SELECT * FROM [nt:base] WHERE LENGTH(a) > 5", "SELECT * FROM [nt:base] AS b WHERE LENGTH(b.a) = 5", "SELECT * FROM [nt:base] WHERE NAME() = 'a'", "SELECT * FROM [nt:base] AS b WHERE NAME(b) = 'a'",
    "SELECT * FROM [nt:base] WHERE LOCALNAME() = 'a'", "SELECT * FROM [nt:base] AS b WHERE LOCALNAME(b) LIKE 'a'", 'SELECT * FROM [nt:base] WHERE SCORE() > 5', 'SELECT * FROM [nt:base] AS b WHERE SCORE(b) > 0.5', "SELECT * FROM [nt:base] WHERE LOWER(a) = 'b'", "SELECT * FROM [nt:base] WHERE UPPER(a) = 'B'", "SELECT * FROM [nt:base] WHERE UPPER(LOWER(a)) = 'B'", "SELECT * FROM [nt:base] WHERE LOWER(NAME()) = 'b'", "SELECT * FROM [nt:base] AS b WHERE LOWER(b.[jcr:a]) LIKE 'b'",
    'SELECT * FROM [nt:base] ORDER BY a', 'SELECT * FROM [nt:base] ORDER BY a ASC', 'SELECT * FROM [nt:base] ORDER BY a DESC, b', 'SELECT * FROM [nt:base] AS b ORDER BY b.a desc, b.[jcr:c] asc', 'SELECT * FROM [nt:base] ORDER BY SCORE() DESC', 'SELECT * FROM [nt:base] ORDER BY LOWER(a)', 'SELECT * FROM [nt:base] ORDER BY a FOO', 'SELECT * FROM [nt:base] ORDER BY a,', 'SELECT * FROM [nt:base] ORDER BY LOWER(a) DESC, UPPER(b), LENGTH(c), NAME(), LOCALNAME()',
    'SELECT * FROM [nt:base] AS a JOIN [nt:x] AS b ON a.c = b.d', 'SELECT * FROM [nt:base] AS a INNER JOIN [nt:x] AS b ON a.c = b.d', 'SELECT * FROM [nt:base] AS a LEFT JOIN [nt:x] AS b ON a.c = b.d', 'SELECT * FROM [nt:base] AS a LEFT OUTER JOIN [nt:x] AS b ON a.c = b.d', 'SELECT * FROM [nt:base] AS a RIGHT OUTER JOIN [nt:x] AS b ON a.[c] = b.[d]', 'SELECT * FROM [nt:base] AS a RIGHT JOIN [nt:x] AS b ON a.c = b.d',
    'SELECT * FROM [nt:base] AS a INNER JOIN [nt:x] AS b ON ISSAMENODE(a, b)', 'SELECT * FROM [nt:base] AS a INNER JOIN [nt:x] AS b ON ISSAMENODE(a, b, [/c])', 'SELECT * FROM [nt:base] AS a INNER JOIN [nt:x] AS b ON ISCHILDNODE(a, b)', 'SELECT * FROM [nt:base] AS a INNER JOIN [nt:x] AS b ON ISDESCENDANTNODE(a, b)', 'SELECT * FROM [nt:base] AS a INNER JOIN [nt:x] AS b', 'SELECT * FROM [nt:base] AS a INNER JOIN [nt:x] AS b ON a = b', 'SELECT * FROM [nt:base] AS a FOO JOIN [nt:x]',
    'SELECT a.x, b.y AS z FROM [nt:base] AS a INNER JOIN [nt:x] AS b ON ISCHILDNODE(a, b) INNER JOIN [nt:z] AS c ON ISCHILDNODE(b, c) WHERE a.x = 5 ORDER BY b.y', 'SELECT x FROM [nt:base] AS a INNER JOIN [nt:x] AS b ON ISCHILDNODE(a, b)', "SELECT * FROM [nt:base] AS a INNER JOIN [nt:x] AS b ON ISCHILDNODE(a, b) WHERE x = 'y'",
    'SELECT * FROM [nt:base] WHERE a =', 'SELECT * FROM [nt:base] WHERE (a = 5', 'SELECT * FROM [nt:base] WHERE a = 5)', 'SELECT * FROM [nt:base] WHERE a = foo', 'SELECT * FROM [nt:base] WHERE a FOO 5', 'SELECT * FROM [nt:base] WHERE', "SELECT * FROM [nt:base] WHERE 'a' = 'b'", 'SELECT * FROM [nt:base] WHERE a.b.c = 5',
] as $sql2) {
    try {
        $query = (new Sql2ToQomQueryConverter($qom))->parse($sql2);
    } catch (Throwable $e) {
        $out['sql2'][] = [$sql2, ['throws', $e::class, $e->getMessage()], null, null];
        continue;
    }
    $out['sql2'][] = [
        $sql2, null,
        typed_call(static fn () => (new QomToSql2QueryConverter(new Sql2Generator(new ValueConverter())))->convert($query)),
        typed_call(static fn () => (new QomToSql1QueryConverter(new Sql1Generator(new ValueConverter())))->convert($query)),
    ];
}
foreach (['', 'a', "it's", 'a"b', 0, -3, 1.0, 1.5, 1.0E+25, 1.0E-10, -0.0, 100000.0, 123456789012345678.0, true, false, null, ['a']] as $value) {
    $out['literal'][] = [
        typed_value($value),
        typed_call(static fn () => (new Sql1Generator(new ValueConverter()))->evalLiteral($value)),
        typed_call(static fn () => (new Sql2Generator(new ValueConverter()))->evalLiteral($value)),
    ];
}
foreach (['foo', "it's", 'a "b"', "a\\b", '-x "y z"', ''] as $text) {
    $out['full_text'][] = [$text, typed_call(static fn () => (new Sql2Generator(new ValueConverter()))->evalFullText($text))];
}

// The commands.
foreach ([
    Command\NodeDumpCommand::class, Command\NodeMoveCommand::class, Command\NodeRemoveCommand::class, Command\NodeTouchCommand::class,
    Command\NodeTypeListCommand::class, Command\NodeTypeRegisterCommand::class, Command\NodesUpdateCommand::class,
    Command\WorkspaceCreateCommand::class, Command\WorkspaceDeleteCommand::class, Command\WorkspaceExportCommand::class,
    Command\WorkspaceImportCommand::class, Command\WorkspaceListCommand::class, Command\WorkspacePurgeCommand::class,
    Command\WorkspaceQueryCommand::class,
] as $class) {
    $command = new $class();
    $definition = $command->getDefinition();
    $out['commands'][] = [
        $command->getName(), $command->getDescription(), $command->getHelp(),
        array_values(array_map(static fn ($a) => [$a->getName(), $a->isRequired(), $a->isArray(), $a->getDescription(), typed_value($a->getDefault())], $definition->getArguments())),
        array_values(array_map(static fn ($o) => [$o->getName(), $o->getShortcut(), $o->isValueRequired(), $o->isValueOptional(), $o->isArray(), $o->getDescription(), typed_value($o->getDefault())], $definition->getOptions())),
    ];
}

// A small tree of nodes for the walkers.
$stubs = new class('stubs') extends TestCase {
    public function of(string $class): object
    {
        return self::createStub($class);
    }
};
$property = static function (int $depth, string $name, int $type, mixed $text, mixed $value = null) use ($stubs): PropertyInterface {
    $stub = $stubs->of(PropertyInterface::class);
    $stub->method('getName')->willReturn($name);
    $stub->method('getDepth')->willReturn($depth);
    $stub->method('getType')->willReturn($type);
    $stub->method('getString')->willReturn($text);
    $stub->method('getValue')->willReturn($value);
    $stub->method('accept')->willReturnCallback(static function (ItemVisitorInterface $visitor) use ($stub): void { $visitor->visit($stub); });

    return $stub;
};
$node = static function (int $depth, string $name, string $path, array $properties = [], array $nodes = []) use ($stubs): NodeInterface {
    $stub = $stubs->of(NodeInterface::class);
    $stub->method('getName')->willReturn($name);
    $stub->method('getPath')->willReturn($path);
    $stub->method('getDepth')->willReturn($depth);
    $stub->method('getIdentifier')->willReturn("id-$name");
    $stub->method('getProperties')->willReturnCallback(static fn () => new ArrayIterator($properties));
    $stub->method('getNodes')->willReturnCallback(static fn () => new ArrayIterator($nodes));
    $stub->method('accept')->willReturnCallback(static function (ItemVisitorInterface $visitor) use ($stub): void { $visitor->visit($stub); });

    return $stub;
};
$target = $node(1, 'target', '/target');
$leaf = $node(3, 'c', '/a/b/c', [$property(4, 'deep', PropertyType::STRING, 'x')]);
$start = $node(1, 'a', '/a', [
    $property(2, 'jcr:primaryType', PropertyType::NAME, 'nt:unstructured'),
    $property(2, 'title', PropertyType::STRING, "one\ttwo\nthree"),
    $property(2, 'long', PropertyType::STRING, str_repeat('0123456789', 13)),
    $property(2, 'list', PropertyType::STRING, ['x', 'y z']),
    $property(2, 'refs', PropertyType::REFERENCE, ['id-1', 'id-2'], [$target, $target]),
    $property(2, 'ref', PropertyType::WEAKREFERENCE, 'id-1', $target),
], [
    $node(2, 'b', '/a/b', [$property(3, 'n', PropertyType::LONG, '5')], [$leaf]),
    $node(2, 'jcr:system', '/a/jcr:system'),
    $node(2, 'rep:policy', '/a/rep:policy'),
]);
$root = $node(0, '', '/', [], [$node(1, 'jcr:system', '/jcr:system'), $node(1, 'x', '/x')]);
foreach ([
    [], ['dump_uuids' => true], ['show_props' => true], ['show_props' => true, 'show_sys_nodes' => true], ['show_sys_nodes' => true],
    ['show_props' => true, 'ref_format' => 'path-of-list'], ['show_props' => true, 'max_line_length' => 10], ['show_props' => true, 'max_line_length' => 0],
    ['show_props' => true, 'max_line_length' => -2],
] as $options) {
    foreach ([-1, 0, 1] as $depth) {
        foreach (['a' => $start, 'root' => $root] as $which => $from) {
            $options += ['dump_uuids' => false, 'ref_format' => 'uuid', 'show_props' => false, 'show_sys_nodes' => false, 'max_line_length' => 120];
            $out['dump'][] = [$which, $options, $depth, typed_call(static function () use ($options, $depth, $from) {
                $output = new BufferedOutput();
                (new PhpcrConsoleDumperHelper())->getTreeWalker($output, $options)->traverse($from, $depth);

                return $output->fetch();
            })];
        }
    }
}
foreach ([false, true] as $breadthFirst) {
    foreach ([-1, 0, 1, 2, 3, 4] as $maxDepth) {
        $visitor = new class($breadthFirst, $maxDepth) extends TraversingItemVisitor {
            public array $log = [];
            protected function entering(PHPCR\ItemInterface $item, int $depth): void { $this->log[] = 'enter '.$item->getName().' '.$depth; }
            protected function leaving(PHPCR\ItemInterface $item, int $depth): void { $this->log[] = 'leave '.$item->getName().' '.$depth; }
        };
        $out['traverse'][] = [$breadthFirst, $maxDepth, typed_call(static function () use ($visitor, $start) {
            $start->accept($visitor);

            return $visitor->log;
        })];
    }
}

$out = array_map(static fn (array $cases) => array_values($cases), $out);
echo '{', "\n";
$groups = [];
foreach ($out as $group => $cases) {
    $lines = array_map(static fn ($case) => json_encode($case, \JSON_THROW_ON_ERROR | \JSON_UNESCAPED_SLASHES | \JSON_UNESCAPED_UNICODE | \JSON_PRESERVE_ZERO_FRACTION), $cases);
    $groups[] = json_encode($group).": [\n".implode(",\n", $lines)."\n]";
}
echo implode(",\n", $groups), "\n}\n";
