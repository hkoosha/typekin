#[cfg(test)]
mod tests {
    use crate::typ::text::cfg::Cfg;
    use crate::typ::text::maker::TextMaker;

    fn reject_at(
        source: &str,
        marker: &str,
    ) {
        let this = syn::parse_str(source);
        assert!(this.is_ok(), "{source}");
        let item = this.unwrap();
        let error = TextMaker::new(
            item,
            Cfg::new(crate::machinery::lib::Konst::None, false),
        )
        .err()
        .expect("unsupported text shape accepted");
        let prefix = &source[..source.find(marker).expect("diagnostic marker")];
        let line = prefix.bytes().filter(|it| *it == b'\n').count() + 1;
        let column = prefix.rsplit('\n').next().unwrap().len();
        let span = error.span().start();
        assert_eq!((span.line, span.column), (line, column), "{source}");
    }

    #[test]
    fn rejects_a_struct_without_exactly_one_tuple_field() {
        for (declaration, marker) in [
            ("struct Value { inner: String }", "{"),
            ("struct Value();", "()"),
            ("struct Value(String, u8);", "(String"),
            ("struct Value;", "Value"),
        ] {
            let source = format!("#[repr(transparent)]\n{declaration}");
            reject_at(&source, marker);
        }
    }

    #[test]
    fn rejects_a_field_that_is_no_text_owner() {
        for field in [
            "&'static mut str",
            "&str",
            "(String,)",
            "Box<String>",
            "String<u8>",
            "[String; 1]",
            "alloc::string::String",
            "std::sync::Arc<str>",
            "u8",
        ] {
            let source =
                format!("#[repr(transparent)]\nstruct Value({field});");
            reject_at(&source, field);
        }
    }

    #[test]
    fn rejects_type_parameter() {
        let source = "
            #[repr(transparent)]
            struct Value<T>(T);
        ";
        let marker = "T";
        reject_at(source, marker);
    }

    #[test]
    fn rejects_where_clause() {
        let source = "
            #[repr(transparent)]
            struct Value(String) where String: Clone;
        ";
        let marker = "where";
        reject_at(source, marker);
    }
}
