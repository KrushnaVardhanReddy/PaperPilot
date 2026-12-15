"""Lightweight pure-Python pipe (``|``) chaining helper for ``paperpilot``.

Example::

    import paperpilot
    from paperpilot_pipe import pipe

    markdown = (
        pdf_bytes
        | pipe(paperpilot.compress, level="medium")
        | pipe(paperpilot.redact, terms=["SSN"])
        | pipe(paperpilot.to_markdown)
    )
"""

from __future__ import annotations

from typing import Any, Callable


class Pipe:
    """Wrap a callable and bound arguments for ``|`` pipeline composition.

    Supports:
    - ``value | Pipe(fn, *args, **kwargs)`` -> ``fn(value, *args, **kwargs)``
    - ``Pipe(fn1) | Pipe(fn2)`` -> composed ``Pipe`` applying ``fn1`` then ``fn2``
    - ``pipe_obj(value)`` -> ``fn(value, *args, **kwargs)``
    - ``pipe_obj.to_langchain()`` -> ``langchain_core.runnables.RunnableLambda``
    """

    def __init__(self, fn: Callable[..., Any], *args: Any, **kwargs: Any) -> None:
        if not callable(fn):
            raise TypeError(f"Pipe expected a callable, got {type(fn).__name__}")
        self.fn = fn
        self.args = args
        self.kwargs = kwargs

    def __call__(self, value: Any) -> Any:
        return self.fn(value, *self.args, **self.kwargs)

    def __ror__(self, other: Any) -> Any:
        return self(other)

    def __or__(self, other: Any) -> Pipe:
        if isinstance(other, Pipe):
            def _composed(value: Any) -> Any:
                return other(self(value))

            return Pipe(_composed)
        if callable(other):
            def _composed(value: Any) -> Any:
                return other(self(value))

            return Pipe(_composed)
        return NotImplemented

    def to_langchain(self) -> Any:
        """Convert this Pipe (or composed pipeline) into a LangChain RunnableLambda."""
        try:
            from langchain_core.runnables import RunnableLambda
        except ImportError as exc:
            raise ImportError(
                "langchain-core is required for to_langchain(). "
                "Install it with: pip install 'usepaperpilot[langchain]'"
            ) from exc
        return RunnableLambda(self)

    def __repr__(self) -> str:
        name = getattr(self.fn, "__name__", repr(self.fn))
        return f"Pipe({name})"


def pipe(fn: Callable[..., Any], *args: Any, **kwargs: Any) -> Pipe:
    """Create a :class:`Pipe` stage from ``fn`` and optional positional/keyword args."""
    return Pipe(fn, *args, **kwargs)


__all__ = ["Pipe", "pipe"]
