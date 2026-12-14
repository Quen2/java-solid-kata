<?php

declare(strict_types=1);

namespace Kata\Tests\Isp;

use Kata\Isp\OldPrinter;
use Kata\Tests\Support\Reflection;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\Attributes\TestDox;
use PHPUnit\Framework\TestCase;

#[TestDox('ISP refactoring tests')]
final class IspRefactoTest extends TestCase
{
    #[Test]
    #[TestDox('Printer.print should keep the same behavior')]
    public function print_should_keep_same_behavior_for_printer(): void
    {
        $printer = new OldPrinter();
        self::assertSame('printing: doc', $printer->print('doc'));
    }

    #[Test]
    #[TestDox('Fat interface should no longer exist after refactor (no MultiFunctionDevice)')]
    public function after_refactor_fat_interface_should_not_exist_anymore(): void
    {
        self::assertNotContains('MultiFunctionDevice', Reflection::fileNames('Isp'));
    }

    #[Test]
    #[TestDox('Non-capable devices should not declare unrelated methods (no BadMethodCallException hacks)')]
    public function non_capable_devices_should_not_declare_unrelated_methods(): void
    {
        $declared = array_map(
            static fn (\ReflectionMethod $m): string => $m->getName(),
            Reflection::declaredMethods(new \ReflectionClass(OldPrinter::class)),
        );

        self::assertNotContains('scan', $declared);
        self::assertNotContains('fax', $declared);
    }

    #[Test]
    #[TestDox('Capabilities are exposed via segregated contracts (Printable, Scannable, Faxable)')]
    public function capabilities_should_be_exposed_via_segregated_contracts(): void
    {
        $printInterface = null;
        $scanInterface = null;
        foreach (Reflection::classesIn('Isp') as $class) {
            if (!$class->isInterface()) {
                continue;
            }
            $printInterface ??= Reflection::hasMethod($class, 'print', ['string'], 'string') ? $class : null;
            $scanInterface ??= Reflection::hasMethod($class, 'scan', ['string'], 'string') ? $class : null;
        }

        self::assertNotNull($printInterface, 'Expected an interface with print(string $content): string');
        self::assertNotNull($scanInterface, 'Expected an interface with scan(string $content): string');
    }
}
