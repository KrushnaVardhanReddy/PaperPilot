import importlib.util
import pytest

from paperpilot_pipe import Pipe, pipe


def _add(x: int, y: int) -> int:
    return x + y


def _mul(x: int, factor: int = 2) -> int:
    return x * factor


def _fmt(x: int, prefix: str = "val=") -> str:
    return f"{prefix}{x}"


def test_single_pipe_with_args_and_kwargs():
    assert (10 | pipe(_add, 5)) == 15
    assert (10 | pipe(_mul, factor=3)) == 30


def test_chained_pipe_pipeline():
    result = (
        10
        | pipe(_add, 5)
        | pipe(_mul, factor=2)
        | pipe(_fmt, prefix="result:")
    )
    assert result == "result:30"


def test_pipe_composition_and_direct_call():
    pipeline = pipe(_add, 5) | pipe(_mul, factor=3) | _fmt
    assert isinstance(pipeline, Pipe)
    assert pipeline(10) == "val=45"
    assert (10 | pipeline) == "val=45"


def test_pipe_requires_callable():
    with pytest.raises(TypeError, match="callable"):
        Pipe(123)  # type: ignore[arg-type]


def test_to_langchain():
    p = pipe(_add, 1) | pipe(_mul, factor=10)
    if importlib.util.find_spec("langchain_core") is not None:
        runnable = p.to_langchain()
        assert runnable.invoke(4) == 50
    else:
        with pytest.raises(ImportError, match="langchain-core"):
            p.to_langchain()
