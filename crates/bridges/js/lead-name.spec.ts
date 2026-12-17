import { describe, expect, it } from 'vitest'

import { leadName } from './lead-name.ts'

describe('the name a legal comment opens with', () => {
  it('is the code the comment names, after any tag', () => {
    expect(leadName('! @license DOMPurify 3.4.16 | (c) Cure53 and other contributors')).toBe('DOMPurify')
    expect(leadName('! regenerator-runtime -- Copyright (c) 2014-present, Facebook, Inc. -- license (MIT)')).toBe(
      'regenerator-runtime',
    )
  })

  it('is none for a comment that opens with no name', () => {
    expect(leadName('! (c) 2016 Jed Watson')).toBeUndefined()
    expect(leadName('! Copyright (c) 2016 Jed Watson. Licensed under the MIT License')).toBeUndefined()
    expect(leadName('! Licences: bridge-probe.LICENSES.txt')).toBeUndefined()
    expect(leadName('just a note about a licence')).toBeUndefined()
  })

  // An SPDX tag names a licence, not the code under it: no embedded notice is wanted for it.
  it('is none for a header that holds an SPDX tag alone', () => {
    expect(leadName('! SPDX-License-Identifier: MIT')).toBeUndefined()
    expect(leadName('! @license SPDX-License-Identifier: MIT')).toBeUndefined()
    expect(leadName('!\n * spdx-license-identifier: Apache-2.0')).toBeUndefined()
    expect(leadName('! SPDX-FileCopyrightText: 2016 Jed Watson')).toBeUndefined()
  })

  it('is still the code named before an SPDX tag', () => {
    expect(leadName('! style-mod 4.1.4\n SPDX-License-Identifier: MIT')).toBe('style-mod')
  })
})
