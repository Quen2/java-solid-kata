<?php

declare(strict_types=1);

namespace Kata\Lsp;

class Sparrow extends Bird
{
    public function fly(): string
    {
        return 'flap';
    }
}
