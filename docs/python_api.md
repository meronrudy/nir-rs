# Python API

- load_cbor(path): returns Graph
- dump_cbor(graph, path): writes canonical bytes
- Dict-like views are order-stable (BTree-backed)
- Plan parity with [nir.read()](../NIR-main/nir/serialization.py:176) / [nir.write()](../NIR-main/nir/serialization.py:204)
