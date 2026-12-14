<?php

declare(strict_types=1);

namespace Kata\Srp;

class Invoice
{
    public function __construct(
        private readonly string $customer,
        private readonly float $amount,
    ) {
    }

    public function summary(): string
    {
        return $this->customer . ' owes ' . $this->amount;
    }

    public function saveToFile(string $path): void
    {
        if (file_put_contents($path, $this->summary() . PHP_EOL) === false) {
            throw new \RuntimeException("Unable to write invoice to $path");
        }
    }

    public function sendEmail(string $to): void
    {
        echo 'Email to ' . $to . ': ' . $this->summary() . PHP_EOL;
    }
}
