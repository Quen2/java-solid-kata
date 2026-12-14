<?php

declare(strict_types=1);

namespace Kata\Tests\Support;

use ReflectionClass;
use ReflectionMethod;
use ReflectionNamedType;

/**
 * Small reflection helpers mirroring the Java version of the kata:
 * list the classes/interfaces declared in `src/<Principle>` and inspect their methods.
 */
final class Reflection
{
    /** @return list<string> file base names (without .php) under src/<Principle> */
    public static function fileNames(string $principle): array
    {
        return array_map(
            static fn (string $relative): string => basename($relative, '.php'),
            self::phpFiles($principle),
        );
    }

    /** @return list<ReflectionClass<object>> every class, interface or trait declared under src/<Principle> */
    public static function classesIn(string $principle): array
    {
        $classes = [];
        foreach (self::phpFiles($principle) as $relative) {
            $fqcn = 'Kata\\' . $principle . '\\' . str_replace('/', '\\', substr($relative, 0, -4));
            if (class_exists($fqcn) || interface_exists($fqcn) || trait_exists($fqcn)) {
                $classes[] = new ReflectionClass($fqcn);
            }
        }

        return $classes;
    }

    /** @return list<ReflectionMethod> methods declared by the class itself (like Java's getDeclaredMethods) */
    public static function declaredMethods(ReflectionClass $class): array
    {
        return array_values(array_filter(
            $class->getMethods(),
            static fn (ReflectionMethod $m): bool => $m->getDeclaringClass()->getName() === $class->getName()
                && !$m->isConstructor(),
        ));
    }

    /** @return list<string|null> declared parameter type names (null when untyped) */
    public static function paramTypes(ReflectionMethod $method): array
    {
        return array_map(
            static fn (\ReflectionParameter $p): ?string => self::typeName($p->getType()),
            $method->getParameters(),
        );
    }

    /** @param list<string> $expected */
    public static function hasParamTypes(ReflectionMethod $method, array $expected): bool
    {
        return self::paramTypes($method) === $expected;
    }

    /** @param list<string> $params */
    public static function hasMethod(ReflectionClass $class, string $name, array $params, string $returnType): bool
    {
        foreach (self::declaredMethods($class) as $method) {
            if ($method->getName() === $name
                && self::hasParamTypes($method, $params)
                && self::typeName($method->getReturnType()) === $returnType) {
                return true;
            }
        }

        return false;
    }

    public static function typeName(?\ReflectionType $type): ?string
    {
        return $type instanceof ReflectionNamedType ? $type->getName() : ($type === null ? null : (string) $type);
    }

    /** @return list<string> paths relative to src/<Principle> */
    private static function phpFiles(string $principle): array
    {
        $root = dirname(__DIR__, 2) . '/src/' . $principle;
        if (!is_dir($root)) {
            return [];
        }

        $files = [];
        $iterator = new \RecursiveIteratorIterator(new \RecursiveDirectoryIterator($root, \FilesystemIterator::SKIP_DOTS));
        foreach ($iterator as $file) {
            if ($file->isFile() && $file->getExtension() === 'php') {
                $files[] = str_replace('\\', '/', substr($file->getPathname(), strlen($root) + 1));
            }
        }
        sort($files);

        return $files;
    }
}
