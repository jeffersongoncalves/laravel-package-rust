<?php

namespace Acme\Widget;

use Spatie\LaravelPackageTools\Package;
use Spatie\LaravelPackageTools\PackageServiceProvider;

class WidgetServiceProvider extends PackageServiceProvider
{
    public function configurePackage(Package $package): void
    {
        $package
            ->name('laravel-widget')
            ->hasConfigFile()
            ->hasViews()
            ->hasMigrations();
    }
}
