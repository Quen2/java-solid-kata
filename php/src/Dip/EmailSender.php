<?php

declare(strict_types=1);

namespace Kata\Dip;

class EmailSender
{
    public function send(string $message): string
    {
        return 'email: ' . $message;
    }
}
