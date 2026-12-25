//! End-to-end rendering tests over real man(7)/mdoc(7) sources.

use sigmaos_mandoc_lib::{sections, RenderBackend, RenderOpts};

const LS_PAGE: &str = r#".TH LS 1 "2024-01-01" "GNU coreutils" "User Commands"
.SH NAME
ls \- list directory contents
.SH SYNOPSIS
.B ls
.RI [ OPTION ]... [ FILE ]...
.SH DESCRIPTION
.PP
List information about the FILEs (the current directory by default).
Sort entries alphabetically if none of \-\-sort nor \-U is specified.
.TP
.B \-l
use a long listing format
.TP
.B \-a
.do not ignore entries starting with .
.SH EXAMPLES
.EX
.nf
ls \-l /tmp
.fi
.EE
"#;

const MDOC_PAGE: &str = r#".Dd March 2024
.Dt FOO 1
.Sh NAME
.Nm foo
.Nd does foo things
.Sh SYNOPSIS
.Nm foo
.Op Fl v
.Sh DESCRIPTION
.Pp
The
.Nm foo
utility does foo things.
.Bl -tag -width Ds
.It Fl v
Enable verbose mode.
.It Fl q
Be quiet.
.El
.Sh SEE ALSO
.Xr bar 1
"#;

#[test]
fn renders_man_page_text() {
    // Arrange
    let opts = RenderOpts::default();
    // Act
    let out = sigmaos_mandoc_lib::render(LS_PAGE, &opts);
    // Assert
    assert!(out.contains("LS(1)"));
    assert!(out.contains("NAME"));
    assert!(out.contains("list directory contents"));
    assert!(out.contains("-l"));
    assert!(out.contains("long listing format"));
}

#[test]
fn mdoc_tagged_list_renders() {
    // Arrange
    let opts = RenderOpts::default();
    // Act
    let out = sigmaos_mandoc_lib::render(MDOC_PAGE, &opts);
    // Assert
    assert!(out.contains("NAME"));
    assert!(out.contains("verbose mode"));
    assert!(out.contains("Be quiet"));
}

#[test]
fn html_output_is_well_formed() {
    // Arrange
    let opts = RenderOpts {
        backend: RenderBackend::Html,
        ..Default::default()
    };
    // Act
    let out = sigmaos_mandoc_lib::render(MDOC_PAGE, &opts);
    // Assert
    assert!(out.starts_with("<!DOCTYPE html>"));
    assert!(out.contains("</html>"));
    assert!(out.contains("<dl>"));
    assert!(out.contains("verbose mode"));
}

#[test]
fn sections_command_lists_all() {
    // Arrange + Act
    let s = sections(LS_PAGE);
    // Assert
    assert_eq!(
        s,
        vec![
            "NAME".to_string(),
            "SYNOPSIS".to_string(),
            "DESCRIPTION".to_string(),
            "EXAMPLES".to_string(),
        ]
    );
}

#[test]
fn width_respected() {
    // Arrange
    let opts = RenderOpts {
        width: 30,
        ..Default::default()
    };
    // Act
    let out = sigmaos_mandoc_lib::render(LS_PAGE, &opts);
    // Assert — body lines fit width (tag lines may exceed slightly)
    let body: Vec<&str> = out.lines().filter(|l| l.contains("information")).collect();
    assert!(body.iter().all(|l| l.len() <= 30));
}
