<?php

declare(strict_types=1);

namespace Kata\Dip;

class NotificationService
{
    public function notifyUser(string $channel, string $message): string
    {
        if (strcasecmp($channel, 'email') === 0) {
            return (new EmailSender())->send($message);
        } elseif (strcasecmp($channel, 'sms') === 0) {
            return (new SmsSender())->send($message);
        }

        return $message;
    }
}
