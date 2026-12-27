use exitd_providers::*;
const A: &str = include_str!("../fixtures/amber.provider");
const B: &str = include_str!("../fixtures/lilac.provider");
#[test]
fn reads_metadata() {
    let a = parse(A).unwrap();
    assert_eq!(a.id(), "amber-1");
    assert_eq!(a.name(), "Amber Archive");
    assert_eq!(a.tags().collect::<Vec<_>>(), ["archive", "sample"]);
    assert_eq!(parse(&B.replace("\n", "\r\n")).unwrap().id(), "lilac");
}

#[test]
fn rejects_structural_errors() {
    use Kind::*;
    for (input, line, kind) in [
        (
            A.replace("schema=1", "schema=2"),
            Some(1),
            UnsupportedSchema,
        ),
        (format!("{A}extra=x"), Some(5), UnknownField),
        (format!("{A}id=b"), Some(5), DuplicateField),
        (format!("{A}bad"), Some(5), Syntax),
        (A.replace("schema=1\n", ""), None, Missing("schema")),
        (A.replace("name=Amber Archive\n", ""), None, Missing("name")),
        ("x".repeat(MAX_BYTES + 1), None, TooLarge),
    ] {
        assert_eq!(parse(&input).unwrap_err(), Error { line, kind });
    }
}

#[test]
fn validates_values() {
    use Kind::*;
    for (from, to, line, kind) in [
        ("amber-1", "A", 2, InvalidId),
        ("amber-1", "", 2, InvalidId),
        ("amber-1", "a--b", 2, InvalidId),
        ("amber-1", "a-", 2, InvalidId),
        ("amber-1", "9a", 2, InvalidId),
        ("Amber Archive", " ", 3, InvalidName),
        ("Amber Archive", "a\tb", 3, InvalidName),
        ("sample,archive", "x,x", 4, DuplicateTag),
        ("sample,archive", "x,", 4, InvalidTag),
        (
            "sample,archive",
            "a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q",
            4,
            TooManyTags,
        ),
    ] {
        assert_eq!(
            parse(&A.replace(from, to)).unwrap_err(),
            Error {
                line: Some(line),
                kind
            }
        );
    }
}
#[test]
fn boundaries() {
    for (from, n) in [("amber-1", 32), ("Amber Archive", 80), ("archive", 32)] {
        assert!(parse(&A.replace(from, &"a".repeat(n))).is_ok());
        assert!(parse(&A.replace(from, &"a".repeat(n + 1))).is_err());
    }
}
