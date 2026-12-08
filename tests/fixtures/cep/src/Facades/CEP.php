<?php

namespace JeffersonGoncalves\CEP\Facades;

use Illuminate\Support\Facades\Facade;

/**
 * @see \JeffersonGoncalves\CEP\CEP
 */
class CEP extends Facade
{
    protected static function getFacadeAccessor(): string
    {
        return 'laravel-cep';
    }
}
