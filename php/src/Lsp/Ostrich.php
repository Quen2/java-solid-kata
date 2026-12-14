<?php

declare(strict_types=1);

namespace Kata\Lsp;

class Ostrich extends Bird
{
    public function fly(): string
    {
        throw new \BadMethodCallException("Ostrich can't fly");
    }
}
