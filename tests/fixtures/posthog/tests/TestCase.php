<?php

namespace JeffersonGoncalves\PostHog\Tests;

use JeffersonGoncalves\PostHog\PostHogServiceProvider;
use Orchestra\Testbench\TestCase as Orchestra;

class TestCase extends Orchestra
{
    protected function getPackageProviders($app): array
    {
        return [
            PostHogServiceProvider::class,
        ];
    }
}
