<?php

namespace JeffersonGoncalves\PostHog\Facades;

use Illuminate\Support\Facades\Facade;

/**
 * @see \JeffersonGoncalves\PostHog\PostHog
 */
class PostHog extends Facade
{
    protected static function getFacadeAccessor(): string
    {
        return 'laravel-posthog';
    }
}
