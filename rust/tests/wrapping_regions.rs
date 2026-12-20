use dumpany::context::Context;
use dumpany::core::{AutoWrapRegion, BreakPolicy, Dump, Dumper, DumperConfig, NoBreakRegion, Text};
use std::io::{Error, Result};

fn dumper(auto_wrap: bool) -> Result<Dumper<Vec<u8>>> {
    Dumper::new(
        Vec::new(),
        DumperConfig {
            auto_wrap,
            line_width: 5,
            ..DumperConfig::default()
        },
    )
}

#[test]
fn configured_mode_is_restored_after_alternating_regions() -> Result<()> {
    for initial in [false, true] {
        let mut out = dumper(initial)?;
        out.no_break_region(|out| {
            out.text("aa bb cc\n")?;
            out.auto_wrap_region(|out| {
                out.text("aa bb cc\n")?;
                out.no_break_region(|out| out.text("aa bb cc\n"))?;
                out.text("aa bb cc\n")
            })?;
            out.text("aa bb cc\n")
        })?;
        out.text("aa bb cc")?;
        let final_lines = if initial { "aa bb\ncc\n" } else { "aa bb cc\n" };
        let expected = format!("aa bb cc\naa bb\ncc\naa bb cc\naa bb\ncc\naa bb cc\n{final_lines}");
        assert_eq!(out.into_inner().unwrap(), expected.as_bytes());
    }
    Ok(())
}

#[test]
fn punctuation_is_not_a_wrap_boundary() -> Result<()> {
    let mut out = dumper(true)?;
    out.text("oversized,word;another tail")?;
    assert_eq!(out.into_inner().unwrap(), b"oversized,word;another\ntail\n");
    Ok(())
}

#[test]
fn text_calls_do_not_split_words() -> Result<()> {
    for recorded in [false, true] {
        let mut out = dumper(true)?;
        if recorded {
            out.open_context(None, None)?;
        }
        out.text("hello")?;
        out.text("world")?;
        if recorded {
            out.close_context(None, false)?;
        }
        assert_eq!(out.into_inner().unwrap(), b"helloworld\n");
    }
    Ok(())
}

#[test]
fn configured_newline_can_span_text_calls() -> Result<()> {
    let mut out = Dumper::new(
        Vec::new(),
        DumperConfig {
            new_line: "\r\n".into(),
            ..DumperConfig::default()
        },
    )?;
    out.text("first\r")?;
    out.text("\nsecond")?;
    assert_eq!(out.into_inner().unwrap(), b"first\r\nsecond\r\n");
    Ok(())
}

#[test]
fn appended_word_is_wrapped() -> Result<()> {
    let mut out = dumper(true)?;
    out.text("123456")?;
    out.text(" is averybignumber")?;
    assert_eq!(out.into_inner().unwrap(), b"123456\nis\naverybignumber\n");
    Ok(())
}

#[test]
fn append_long_word_that_does_not_fit() -> Result<()> {
    let mut out = dumper(true)?;
    out.text("123456 ")?;
    out.text("789ABC")?;
    assert_eq!(out.into_inner().unwrap(), b"123456\n789ABC\n");
    Ok(())
}

#[test]
fn break_long_words_that_does_not_fit() -> Result<()> {
    let mut out = dumper(true)?;
    out.text("123456 789ABC")?;
    assert_eq!(out.into_inner().unwrap(), b"123456\n789ABC\n");
    Ok(())
}

#[test]
fn identical_regions_do_not_toggle_and_dump_values_are_composable() -> Result<()> {
    let mut out = dumper(false)?;
    AutoWrapRegion(AutoWrapRegion(Text("aa bb cc"))).dump(&mut out)?;
    out.new_line(None)?;
    NoBreakRegion(NoBreakRegion(Text("aa bb cc"))).dump(&mut out)?;
    assert_eq!(out.into_inner().unwrap(), b"aa bb\ncc\naa bb cc\n");
    Ok(())
}

#[test]
fn regions_override_join_items_and_inherit_uses_the_current_mode() -> Result<()> {
    for policy in [
        BreakPolicy::Inherit,
        BreakPolicy::Always,
        BreakPolicy::AsNeeded,
    ] {
        let mut out = dumper(false)?;
        out.join_with_breaks([AutoWrapRegion(Text("aa bb cc"))], Text(", "), policy)?;
        assert_eq!(out.into_inner().unwrap(), b"aa bb\ncc\n");
    }
    let mut out = dumper(false)?;
    out.join([Text("aa bb"), Text("cc")], Text(" "))?;
    assert_eq!(out.into_inner().unwrap(), b"aa bb cc\n");
    Ok(())
}

#[test]
fn no_break_literals_remain_indivisible_in_wrapped_regions() -> Result<()> {
    let mut out = dumper(false)?;
    out.auto_wrap_region(|out| out.no_break("aa bb cc"))?;
    assert_eq!(out.into_inner().unwrap(), b"aa bb cc\n");
    Ok(())
}

#[test]
fn contexts_align_inside_wrapped_regions_and_errors_are_terminal() -> Result<()> {
    let mut out = dumper(false)?;
    out.auto_wrap_region(|out| {
        Context::new(Some("- "), None).with(out, |out| out.text("aa bb cc"))
    })?;
    assert_eq!(out.into_inner().unwrap(), b"- aa\n  bb\n  cc\n");
    let mut out = dumper(true)?;
    let error = out
        .auto_wrap_region::<()>(|out| {
            out.text("partial")?;
            Err(Error::other("original"))
        })
        .unwrap_err();
    assert_eq!(error.to_string(), "original");
    assert!(out.finish().is_err());
    assert!(out.get_ref().is_empty());
    Ok(())
}
