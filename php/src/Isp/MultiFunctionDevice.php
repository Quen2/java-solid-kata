<?php

declare(strict_types=1);

namespace Kata\Isp;

interface MultiFunctionDevice
{
    public function print(string $content): string;

    public function scan(string $content): string;

    public function fax(string $content): string;
}
