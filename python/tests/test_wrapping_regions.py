import io

import pytest

from dumpany import AutoWrapRegion, BreakPolicy, Context, Dumper, Join, NoBreak, NoBreakRegion


def render(value, auto_wrap=True):
    stream = io.StringIO()
    dumper = Dumper(stream, line_width=5, auto_wrap=auto_wrap)
    dumper.dump(value)
    dumper.finish()
    return stream.getvalue()


@pytest.mark.parametrize("initial", [False, True])
def test_alternating_regions_restore_the_initial_mode(initial):
    value = [NoBreakRegion([
        "aa bb cc\n",
        AutoWrapRegion([
            "aa bb cc\n", NoBreakRegion("aa bb cc\n"), "aa bb cc\n",
        ]),
        "aa bb cc\n",
    ]), "aa bb cc"]
    tail = "aa bb\ncc\n" if initial else "aa bb cc\n"
    assert render(value, initial) == "aa bb cc\naa bb\ncc\naa bb cc\naa bb\ncc\naa bb cc\n" + tail


def test_break_after_long_word():
    value = AutoWrapRegion(["123456", " ok is fine"])
    assert render(value) == "123456\nok is\nfine\n"


def test_breaks_correctly_after_long_word():
    value = AutoWrapRegion(["123456 ok is fine"])
    assert render(value) == "123456\nok is\nfine\n"


def test_fragment():
    value = ["hel", "lo"]
    assert render(value) == "hello\n"


def test_short_line():
    value = ["hel\n", "lo\n", "my\n", "dear"]
    assert render(value) == "hel\nlo\nmy\ndear\n"


def test_identical_regions_and_no_break_literals():
    assert render(AutoWrapRegion(AutoWrapRegion("aa bb cc")), False) == "aa bb\ncc\n"
    assert render(NoBreakRegion(NoBreakRegion("aa bb cc"))) == "aa bb cc\n"
    assert render(AutoWrapRegion(NoBreak("aa bb cc")), False) == "aa bb cc\n"


@pytest.mark.parametrize("policy", [BreakPolicy.Inherit, BreakPolicy.Always, BreakPolicy.AsNeeded])
def test_explicit_regions_override_join_item_wrapping(policy):
    assert render(Join(", ", [AutoWrapRegion("aa bb cc")], breaks=policy), False) == "aa bb\ncc\n"


def test_context_alignment():
    assert render(AutoWrapRegion(Context("aa bb cc", prefix="- ")), False) == "- aa\n  bb\n  cc\n"


def test_callbacks_are_not_repeated_and_errors_are_preserved():
    calls = []

    def contents():
        calls.append(1)
        yield "aa bb cc"

    assert render(AutoWrapRegion(contents()), False) == "aa bb\ncc\n"
    assert calls == [1]
    failure = ValueError("original")

    def broken():
        yield "partial"
        raise failure

    stream = io.StringIO()
    dumper = Dumper(stream)
    with pytest.raises(ValueError) as caught:
        dumper.dump(AutoWrapRegion(broken()))
    assert caught.value is failure
    assert stream.getvalue() == ""
    with pytest.raises(OSError, match="failed"):
        dumper.finish()


def test_cycles_and_configured_line_endings():
    contents = []
    contents.append(AutoWrapRegion(contents))
    with pytest.raises(ValueError, match="cycle"):
        render(contents, False)
    stream = io.StringIO()
    dumper = Dumper(stream, line_width=5, auto_wrap=False, new_line="\r\n")
    dumper.dump(AutoWrapRegion("aa bb cc"))
    dumper.finish()
    assert stream.getvalue() == "aa bb\r\ncc\r\n"
