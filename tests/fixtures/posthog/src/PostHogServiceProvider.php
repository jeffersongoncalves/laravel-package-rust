<?php

namespace JeffersonGoncalves\PostHog;

use Spatie\LaravelPackageTools\Package;
use Spatie\LaravelPackageTools\PackageServiceProvider;

class PostHogServiceProvider extends PackageServiceProvider
{
    public function configurePackage(Package $package): void
    {
        $package
            ->name('laravel-posthog')
            ->hasConfigFile()
            ->hasViews()
            ->hasMigrations();
    }
}
