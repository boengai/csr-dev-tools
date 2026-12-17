/*! @license licensed's own header | (c) its authors */
import { part } from 'licensed-dep'
import { extra } from 'licensed-optional'
import { peer } from 'licensed-peer'

export const word = () => part() + peer() + extra()
