<?php

declare(strict_types=1);

namespace Kata\Isp;

class OldPrinter implements MultiFunctionDevice
{
    public function print(string $content): string
    {
        return 'printing: ' . $content;
    }

    public function scan(string $content): string
    {
        throw new \BadMethodCallException('OldPrinter cannot scan');
    }

    public function fax(string $content): string
    {
        throw new \BadMethodCallException('OldPrinter cannot fax');
    }
}
