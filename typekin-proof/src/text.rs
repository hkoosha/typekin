use crate::vouch::Vouch;

/// The storage returned by a text type's `into_inner()`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum TextOwner {
    /// `String`.
    String = 0,
    /// `Box<str>`.
    BoxStr = 1,
    /// `Arc<str>`.
    ArcStr = 2,
    /// `&'static str`.
    StaticStr = 3,
}

/// The text a [`TextKin`](crate::TextKin) type can hold.
///
/// Every `with_*` builder returns an unvouched domain, even when called on
/// a vouched one. A text domain stores no `T`, even for an owning type.
pub struct TextDomain<T> {
    owner: TextOwner,
    values: Option<&'static [&'static str]>,
    length: (u64, u64),
    chars: &'static [(u32, u32)],
    declaration: u64,
    vouch: Vouch<T>,
}

// Not derived: a derive would ask for `T: Copy`, but no `T` is stored here,
// and most text types own a `String`.
impl<T> Copy for TextDomain<T> {}

impl<T> Clone for TextDomain<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> TextDomain<T> {
    /// Every text, as published for a visible field.
    #[must_use]
    pub const fn new(owner: TextOwner) -> Self {
        return Self {
            owner,
            values: None,
            length: (0, usize::MAX as u64),
            chars: &[(0, char::MAX as u32)],
            declaration: 0,
            vouch: None,
        };
    }

    /// The storage returned by `into_inner()`.
    #[must_use]
    pub const fn owner(&self) -> TextOwner {
        return self.owner;
    }

    /// Restrict the text to a set of literals.
    #[must_use]
    pub const fn with_values(
        mut self,
        values: &'static [&'static str],
    ) -> Self {
        self.values = Some(values);
        self.vouch = None;
        return self;
    }

    /// The literal set, or `None` if no such restriction is published.
    #[must_use]
    pub const fn values(&self) -> Option<&'static [&'static str]> {
        return self.values;
    }

    /// Publish inclusive bounds on the byte length. Bounds written for a
    /// wider platform are not truncated to `usize`.
    #[must_use]
    pub const fn with_length(
        mut self,
        lo: u64,
        hi: u64,
    ) -> Self {
        self.length = (lo, hi);
        self.vouch = None;
        return self;
    }

    /// The inclusive byte length bounds.
    #[must_use]
    pub const fn length(&self) -> (u64, u64) {
        return self.length;
    }

    /// Publish the allowed characters as sorted, disjoint inclusive ranges
    /// of Unicode code points. Ranges may span the surrogate code points.
    #[must_use]
    pub const fn with_chars(
        mut self,
        chars: &'static [(u32, u32)],
    ) -> Self {
        self.chars = chars;
        self.vouch = None;
        return self;
    }

    /// The inclusive ranges of allowed code points.
    #[must_use]
    pub const fn chars(&self) -> &'static [(u32, u32)] {
        return self.chars;
    }

    /// Record the declaration hash checked by the literal macro.
    #[must_use]
    pub const fn with_declaration(
        mut self,
        hash: u64,
    ) -> Self {
        self.declaration = hash;
        self.vouch = None;
        return self;
    }

    /// The declaration hash, zero by default.
    #[must_use]
    pub const fn declaration(&self) -> u64 {
        return self.declaration;
    }

    /// Promise that proofs may rely on this domain.
    ///
    /// # Safety
    ///
    /// For every `T` safe code can obtain, `into_inner()` must return the
    /// published owner and its text must satisfy **every** published fact:
    /// literal membership if present, byte length and allowed characters.
    /// Other types may skip validation on this promise and rely on the
    /// result in unsafe code.
    #[allow(unsafe_code)]
    #[must_use]
    pub const unsafe fn vouched(mut self) -> Self {
        self.vouch = Some(core::marker::PhantomData);
        return self;
    }

    /// Whether proofs may trust this domain for `T`.
    #[must_use]
    pub const fn is_vouched(&self) -> bool {
        return self.vouch.is_some();
    }

    /// Typekin expansions' interface for `typekin` friends. Only a vouched
    /// source can justify skipping a check. The target describes the checks
    /// at ingress, not necessarily what a visible field publishes. Neither
    /// `parsed` nor callbacks are part of this implication.
    #[doc(hidden)]
    #[must_use]
    pub const fn implies<U>(
        &self,
        target: &TextDomain<U>,
    ) -> bool {
        if !self.is_vouched() {
            return false;
        }
        if let Some(values) = self.values {
            let mut index = 0;
            while index < values.len() {
                if !target.admits(values[index]) {
                    return false;
                }
                index += 1;
            }
            return true;
        }
        if target.values.is_some()
            || self.length.0 < target.length.0
            || self.length.1 > target.length.1
        {
            return false;
        }

        // Generated target ranges are maximal, so each source range must
        // fit in one. The ranges on both sides are sorted.
        let mut source = 0;
        let mut dest = 0;
        while source < self.chars.len() {
            let (lo, hi) = self.chars[source];
            while dest < target.chars.len() && target.chars[dest].1 < lo {
                dest += 1;
            }
            if dest == target.chars.len()
                || target.chars[dest].0 > lo
                || target.chars[dest].1 < hi
            {
                return false;
            }
            source += 1;
        }
        return true;
    }

    /// Check a source literal, including its byte length and each Unicode
    /// scalar. `str::chars` is not const; `str` guarantees valid UTF-8.
    #[must_use]
    const fn admits(
        &self,
        value: &str,
    ) -> bool {
        let len = value.len() as u64;
        if len < self.length.0 || len > self.length.1 {
            return false;
        }
        if let Some(values) = self.values {
            let mut index = 0;
            while index < values.len()
                && !TextDomain::same(value, values[index])
            {
                index += 1;
            }
            if index == values.len() {
                return false;
            }
        }
        if matches!(self.chars, [(0, hi)] if *hi == char::MAX as u32) {
            return true;
        }
        let bytes = value.as_bytes();
        let mut offset = 0;
        while offset < bytes.len() {
            let byte = bytes[offset];
            offset += 1;
            let mut code = byte as u32;
            if !byte.is_ascii() {
                let width = byte.leading_ones() as usize;
                code &= 0x7f >> width;
                let end = offset + width - 1;
                while offset < end {
                    code = (code << 6) | (bytes[offset] as u32 & 0x3f);
                    offset += 1;
                }
            }
            let mut index = 0;
            while index < self.chars.len() && self.chars[index].1 < code {
                index += 1;
            }
            if index == self.chars.len() || self.chars[index].0 > code {
                return false;
            }
        }
        return true;
    }
}

impl TextDomain<()> {
    /// Typekin expansions' const `str` equality on stable.
    #[doc(hidden)]
    #[must_use]
    #[inline(always)]
    pub const fn same(
        lhs: &str,
        rhs: &str,
    ) -> bool {
        let (lhs, rhs) = (lhs.as_bytes(), rhs.as_bytes());
        if lhs.len() != rhs.len() {
            return false;
        }
        let mut index = 0;
        while index < lhs.len() {
            if lhs[index] != rhs[index] {
                return false;
            }
            index += 1;
        }
        return true;
    }
}
