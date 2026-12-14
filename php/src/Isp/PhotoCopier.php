<?php

declare(strict_types=1);

namespace Kata\Isp;

class PhotoCopier implements MultiFunctionDevice
{
    public function print(string $content): string
    {
        return 'printing: ' . $content;
    }

    public function scan(string $content): string
    {
        return 'scanning: ' . $content;
    }

    public function fax(string $content): string
    {
        throw new \BadMethodCallException('PhotoCopier cannot fax');
    }
}
