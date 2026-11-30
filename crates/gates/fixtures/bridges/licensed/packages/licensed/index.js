/*! @license licensed's own header | (c) its authors */
import { peer } from 'licensed-peer'
import { part } from 'licensed-dep'

export const word = () => part() + peer()
