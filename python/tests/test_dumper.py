import io

import pytest

from dumpany import Dumper, NewLine


def test_dump_and_finalization():
    stream = io.StringIO()
    dumper = Dumper(stream)
    dumper.dump("héllo ")
    dumper.dump("世界 🦀")
    dumper.finish()
    assert stream.getvalue() == "héllo 世界 🦀\n"
    assert not stream.closed
    dumper.finish()
    assert stream.getvalue() == "héllo 世界 🦀\n"
    with pytest.raises(OSError, match="finalized"):
        dumper.dump("too late")


def test_constructor_configuration():
    stream = io.StringIO()
    dumper = Dumper(stream, line_width=5, new_line="\r\n")
    dumper.dump("hello world")
    dumper.finish()
    assert stream.getvalue() == "hello\r\nworld\r\n"


def test_negative_line_width_is_rejected():
    with pytest.raises(OverflowError):
        Dumper(io.StringIO(), line_width=-1)


@pytest.mark.parametrize("indent_width", [0, 2, 4])
def test_configurable_indent_width(indent_width):
    stream = io.StringIO()
    dumper = Dumper(stream, indent_width=indent_width)
    dumper.dump(["parent:", NewLine(increment=1), "child:",
                 NewLine(increment=1), "value", NewLine(decrement=2), "root"])
    dumper.finish()
    assert stream.getvalue() == (
        "parent:\n" + " " * indent_width + "child:\n"
        + " " * (2 * indent_width) + "value\nroot\n"
    )


def test_default_indent_width():
    stream = io.StringIO()
    dumper = Dumper(stream)
    dumper.dump(["parent:", NewLine(increment=1), "child"])
    dumper.finish()
    assert stream.getvalue() == "parent:\n    child\n"


def test_negative_indent_width_is_rejected():
    with pytest.raises(OverflowError):
        Dumper(io.StringIO(), indent_width=-1)


def test_empty_line_ending_is_rejected():
    with pytest.raises(ValueError, match="line ending must not be empty"):
        Dumper(io.StringIO(), new_line="")


@pytest.mark.parametrize("delimiter", ["\r\n", "<br>"])
def test_text_uses_configured_line_ending(delimiter):
    stream = io.StringIO()
    dumper = Dumper(stream, new_line=delimiter)
    dumper.dump(f"first{delimiter}last\nline")
    dumper.finish()
    assert stream.getvalue() == f"first{delimiter}last\nline{delimiter}"


def test_stream_errors_are_reported():
    class BrokenStream:
        def write(self, text):
            raise ValueError("write failed")

    dumper = Dumper(BrokenStream())
    dumper.dump("hello")
    with pytest.raises(ValueError, match="write failed"):
        dumper.finish()
