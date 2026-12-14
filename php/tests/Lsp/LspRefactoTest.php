<?php

declare(strict_types=1);

namespace Kata\Tests\Lsp;

use Kata\Lsp\Bird;
use Kata\Lsp\Ostrich;
use Kata\Lsp\Sparrow;
use Kata\Tests\Support\Reflection;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\Attributes\TestDox;
use PHPUnit\Framework\TestCase;

#[TestDox('LSP refactoring tests')]
final class LspRefactoTest extends TestCase
{
    #[Test]
    #[TestDox('Sparrow.fly should keep the same behavior')]
    public function fly_should_keep_same_behavior_for_sparrow(): void
    {
        $sparrow = new Sparrow();
        self::assertSame('flap', $sparrow->fly());
    }

    #[Test]
    #[TestDox('Bird should no longer expose non-LSP method fly()')]
    public function after_refactor_bird_should_not_have_non_lsp_methods_anymore(): void
    {
        self::assertFalse(self::declaresFly(Bird::class));
    }

    #[Test]
    #[TestDox('Non-flying birds should not define a fly() method (no BadMethodCallException hacks)')]
    public function non_flying_birds_should_not_define_fly_method(): void
    {
        self::assertFalse(self::declaresFly(Ostrich::class));
    }

    #[Test]
    #[TestDox('Flying capability is extracted behind a Flyable contract with a fly() method')]
    public function flying_capability_should_be_exposed_via_contract(): void
    {
        $flyable = null;
        foreach (Reflection::classesIn('Lsp') as $class) {
            if ($class->isInterface() && $class->getShortName() === 'Flyable') {
                $flyable = $class;
            }
        }

        self::assertNotNull($flyable, 'Expected an interface Kata\Lsp\Flyable');
        self::assertTrue(Reflection::hasMethod($flyable, 'fly', [], 'string'));
    }

    private static function declaresFly(string $class): bool
    {
        foreach (Reflection::declaredMethods(new \ReflectionClass($class)) as $method) {
            if ($method->getName() === 'fly' && $method->getNumberOfParameters() === 0) {
                return true;
            }
        }

        return false;
    }
}
