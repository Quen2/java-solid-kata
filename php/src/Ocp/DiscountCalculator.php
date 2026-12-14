<?php

declare(strict_types=1);

namespace Kata\Ocp;

class DiscountCalculator
{
    public function computeDiscount(?string $customerType, float $amount): float
    {
        if ($customerType === null) {
            return 0.0;
        }

        return match (strtoupper($customerType)) {
            'STANDARD' => 0.0,
            'PREMIUM' => $amount * 0.10,
            'VIP' => $amount * 0.20,
            default => 0.0,
        };
    }
}
