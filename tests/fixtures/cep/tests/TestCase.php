<?php

namespace JeffersonGoncalves\CEP\Tests;

use JeffersonGoncalves\CEP\CEPServiceProvider;
use Orchestra\Testbench\TestCase as Orchestra;

class TestCase extends Orchestra
{
    protected function getPackageProviders($app): array
    {
        return [
            CEPServiceProvider::class,
        ];
    }
}
