<?php

declare(strict_types=1);

namespace Kata\Tests\Srp;

use Kata\Srp\Invoice;
use Kata\Tests\Support\Reflection;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\Attributes\TestDox;
use PHPUnit\Framework\TestCase;

#[TestDox('SRP refactoring tests')]
final class SrpRefactoTest extends TestCase
{
    #[Test]
    #[TestDox('Invoice.summary should keep the same behavior')]
    public function summary_should_keep_same_behavior(): void
    {
        $invoice = new Invoice('Alice', 42.5);

        self::assertSame('Alice owes 42.5', $invoice->summary());
    }

    #[Test]
    #[TestDox('Invoice should no longer contain non-SRP methods (saveToFile, sendEmail)')]
    public function after_refactor_invoice_should_not_have_non_srp_methods_anymore(): void
    {
        $names = array_map(
            static fn (\ReflectionMethod $m): string => $m->getName(),
            Reflection::declaredMethods(new \ReflectionClass(Invoice::class)),
        );

        foreach (['saveToFile', 'sendEmail', 'save', 'send'] as $forbidden) {
            self::assertNotContains($forbidden, $names);
        }
    }

    #[Test]
    #[TestDox('Responsibilities are extracted into dedicated classes with proper methods and signatures')]
    public function responsibilities_should_be_extracted_to_dedicated_classes(): void
    {
        $expectedMethods = [
            'saveToFile' => [Invoice::class, 'string'],
            'send' => [Invoice::class, 'string'],
        ];

        $otherClasses = array_filter(
            Reflection::classesIn('Srp'),
            static fn (\ReflectionClass $c): bool => $c->getName() !== Invoice::class,
        );

        foreach ($expectedMethods as $keyword => $expectedParams) {
            $found = false;
            foreach ($otherClasses as $class) {
                foreach (Reflection::declaredMethods($class) as $method) {
                    $found = $found || Reflection::hasParamTypes($method, $expectedParams);
                }
            }

            self::assertTrue($found, "Expected a method like $keyword(Invoice \$invoice, string \$x) outside Invoice");
        }
    }
}
