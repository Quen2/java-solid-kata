<?php

declare(strict_types=1);

namespace Kata\Tests\Ocp;

use Kata\Ocp\DiscountCalculator;
use Kata\Tests\Support\Reflection;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\Attributes\TestDox;
use PHPUnit\Framework\TestCase;

#[TestDox('OCP refactoring tests')]
final class OcpRefactoTest extends TestCase
{
    #[Test]
    #[TestDox('Calculator should no longer expose non-OCP method computeDiscount(string, float)')]
    public function after_refactor_calculator_should_not_have_non_ocp_methods_anymore(): void
    {
        $hasBadMethod = false;
        foreach (Reflection::declaredMethods(new \ReflectionClass(DiscountCalculator::class)) as $method) {
            $hasBadMethod = $hasBadMethod || Reflection::hasParamTypes($method, ['float']);
        }

        self::assertFalse($hasBadMethod);
    }

    #[Test]
    #[TestDox('Responsibilities are extracted into dedicated classes with an apply(float) method')]
    public function responsibilities_should_be_extracted_to_dedicated_classes(): void
    {
        $foundApplyMethod = false;
        foreach (Reflection::classesIn('Ocp') as $class) {
            if ($class->getName() === DiscountCalculator::class) {
                continue;
            }
            foreach (Reflection::declaredMethods($class) as $method) {
                $foundApplyMethod = $foundApplyMethod || Reflection::hasParamTypes($method, ['float']);
            }
        }

        self::assertTrue($foundApplyMethod);
    }

    #[Test]
    #[TestDox('Calculator should not rely on string-based conditions in computeDiscount')]
    public function after_refactor_calculator_should_not_have_hardcoded_conditions(): void
    {
        $hasStringBasedMethod = false;
        foreach (Reflection::declaredMethods(new \ReflectionClass(DiscountCalculator::class)) as $method) {
            if ($method->getName() === 'computeDiscount') {
                $hasStringBasedMethod = $hasStringBasedMethod || in_array('string', Reflection::paramTypes($method), true);
            }
        }

        self::assertFalse($hasStringBasedMethod);
    }

    #[Test]
    #[TestDox('Discount strategies share a common contract (interface or abstract class)')]
    public function discount_strategies_should_share_common_contract(): void
    {
        $hasCommonContract = false;
        foreach (Reflection::classesIn('Ocp') as $class) {
            $hasCommonContract = $hasCommonContract || $class->isInterface() || $class->isAbstract();
        }

        self::assertTrue($hasCommonContract);
    }
}
