<?php

declare(strict_types=1);

namespace Kata\Dip;

class SmsSender
{
    public function send(string $message): string
    {
        return 'sms: ' . $message;
    }
}
