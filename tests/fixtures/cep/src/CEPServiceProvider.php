<?php

namespace JeffersonGoncalves\CEP;

use Spatie\LaravelPackageTools\Package;
use Spatie\LaravelPackageTools\PackageServiceProvider;

class CEPServiceProvider extends PackageServiceProvider
{
    public function configurePackage(Package $package): void
    {
        $package
            ->name('laravel-cep')
            ->hasConfigFile()
            ->hasViews()
            ->hasMigrations();
    }
}
