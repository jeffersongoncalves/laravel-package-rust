<?php

namespace Acme\Widget\Tests;

use Acme\Widget\WidgetServiceProvider;
use Orchestra\Testbench\TestCase as Orchestra;

class TestCase extends Orchestra
{
    protected function getPackageProviders($app): array
    {
        return [
            WidgetServiceProvider::class,
        ];
    }
}
