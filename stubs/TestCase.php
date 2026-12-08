<?php

namespace {NAMESPACE}\Tests;

use {NAMESPACE}\{CLASS}ServiceProvider;
use Orchestra\Testbench\TestCase as Orchestra;

class TestCase extends Orchestra
{
    protected function getPackageProviders($app): array
    {
        return [
            {CLASS}ServiceProvider::class,
        ];
    }
}
