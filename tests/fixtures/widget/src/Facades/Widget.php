<?php

namespace Acme\Widget\Facades;

use Illuminate\Support\Facades\Facade;

/**
 * @see \Acme\Widget\Widget
 */
class Widget extends Facade
{
    protected static function getFacadeAccessor(): string
    {
        return 'laravel-widget';
    }
}
