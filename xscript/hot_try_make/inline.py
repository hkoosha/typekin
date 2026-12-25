#!/usr/bin/env python3
"""What inlining `hot::FieldReader::try_make` is worth. `README.md` beside this file holds the results.

    python3 xscript/hot_try_make/inline.py
    python3 xscript/hot_try_make/inline.py --levels 2 --toolchain nightly
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from hot_inline import main

main(__file__, nightly=True)
