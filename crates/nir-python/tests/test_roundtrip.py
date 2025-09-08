import os
import tempfile
import pytest

try:
    from nir_python import load_cbor, dump_cbor  # type: ignore
except Exception:
    load_cbor = None
    dump_cbor = None

@pytest.mark.skipif(load_cbor is None, reason="extension-module not built")
def test_roundtrip_tmp():
    with tempfile.TemporaryDirectory() as d:
        p = os.path.join(d, "g.nirc")
        dump_cbor(p)
        s = load_cbor(p)
        assert "Graph(id=demo" in s
