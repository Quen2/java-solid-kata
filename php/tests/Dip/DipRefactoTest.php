<?php

declare(strict_types=1);

namespace Kata\Tests\Dip;

use Kata\Dip\EmailSender;
use Kata\Dip\NotificationService;
use Kata\Tests\Support\Reflection;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\Attributes\TestDox;
use PHPUnit\Framework\TestCase;

#[TestDox('DIP refactoring tests')]
final class DipRefactoTest extends TestCase
{
    private const MESSAGE_SENDER = 'Kata\\Dip\\MessageSender';

    #[Test]
    #[TestDox('EmailSender.send should keep the same behavior')]
    public function send_should_keep_same_behavior_for_email_sender(): void
    {
        $emailSender = new EmailSender();
        self::assertSame('email: hello', $emailSender->send('hello'));
    }

    #[Test]
    #[TestDox('A MessageSender contract exists with send(string) method')]
    public function message_sender_contract_should_exist(): void
    {
        $messageSender = null;
        foreach (Reflection::classesIn('Dip') as $class) {
            if ($class->isInterface() && $class->getShortName() === 'MessageSender') {
                $messageSender = $class;
            }
        }

        self::assertNotNull($messageSender, 'Expected an interface Kata\Dip\MessageSender');
        self::assertTrue(Reflection::hasMethod($messageSender, 'send', ['string'], 'string'));
    }

    #[Test]
    #[TestDox('NotificationService depends on abstraction via constructor injection')]
    public function notification_service_should_use_constructor_injection(): void
    {
        $class = new \ReflectionClass(NotificationService::class);
        $constructor = $class->getConstructor();

        $hasCtorWithInterface = $constructor !== null
            && Reflection::hasParamTypes($constructor, [self::MESSAGE_SENDER]);
        self::assertTrue($hasCtorWithInterface, 'Expected __construct(MessageSender $sender)');

        // No constructor at all means an implicit no-arg one.
        $hasNoArgCtor = $constructor === null || $constructor->getNumberOfParameters() === 0;
        self::assertFalse($hasNoArgCtor);

        $hasConcreteField = false;
        foreach ($class->getProperties() as $property) {
            $type = Reflection::typeName($property->getType());
            $hasConcreteField = $hasConcreteField
                || in_array($type, [EmailSender::class, 'Kata\\Dip\\SmsSender'], true);
        }
        self::assertFalse($hasConcreteField);
    }

    #[Test]
    #[TestDox('High-level notify method delegates to injected abstraction (single string parameter)')]
    public function notification_service_should_expose_simple_notify_api(): void
    {
        $methods = Reflection::declaredMethods(new \ReflectionClass(NotificationService::class));

        $hasSimpleNotify = false;
        $hasChannelBasedApi = false;
        foreach ($methods as $method) {
            $hasSimpleNotify = $hasSimpleNotify
                || (Reflection::typeName($method->getReturnType()) === 'string'
                    && Reflection::hasParamTypes($method, ['string']));
            $hasChannelBasedApi = $hasChannelBasedApi
                || (str_contains(strtolower($method->getName()), 'notify')
                    && Reflection::hasParamTypes($method, ['string', 'string']));
        }

        self::assertTrue($hasSimpleNotify);
        self::assertFalse($hasChannelBasedApi);
    }
}
