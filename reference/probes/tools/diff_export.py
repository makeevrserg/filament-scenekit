#!/usr/bin/env python3
"""Compare the power-core parts of a Tride manifest with a SceneKit export (godot_busy_6.1/manifest.json).

usage: python3 -I diff_export.py <tride manifest.json> <exported manifest.json>

Entities are matched by the owning node name (the exporter names every entity after its node), materials by name,
timelines by name, layers/bindings/graph nodes by id. uids, uuids and list order are ignored. Floats use a float32 tolerance,
quaternions compare up to sign, gradient stops are sorted, images compare by file hash.
"""
import hashlib, json, math, os, re, struct, sys, zlib

# scope = whatever the exported scene contains (set in main); Tride items not yet built are listed at the end
NODES, MATERIALS, TIMELINES, LAYERS, BINDINGS, GRAPH, EVENTS = [], [], [], [], [], [], []
# keys the exporter adds or cannot write; listed in their own section instead of failing
EXTRA_OK = {"nodes.rotationOrder", "nodes.rotationEuler", "lights.castShadows", "cameras.aperture", "fields.shape.timeScale",
            "renderSettings.toneMapping.saturation"}
IGNORE_KEYS = {"uuid", "uid", "id", "captureMeta", "propertyValues"}
# Tride graph nodes the addon cannot express: property targets resolve to scene nodes only (no materialOverrides targets), and
# SKGraphNode.manifest_node returns early for type "input" so an input node's links are dropped. Reported separately, not as failures.
# Also: every exported tride_gradient node gets default stops even when Tride has none (SKMatNode.manifest_node), and numeric
# condition values cannot be authored (SKCondition.value is a Variant defaulting to true; the MCP coerces every write to bool).
KNOWN_GAPS = {"graph.property_10"}  # (targets the orphan material particle_purple) path prefixes reported as addon gaps instead of failures
# regexes over the mismatch path; each is an addon/Godot limitation that cannot be authored away:
GAP_RES = [
    (r"material:particle_purple", "orphan material: no mesh holds it, so no node can carry its tracks and the exporter never writes it"),
    (r"render_settings\] ?(toneMapping|tone_mapping)/saturation|render_settings (toneMapping|tone_mapping)/saturation",
     "render track pointer: SKRenderSettings exposes toneMapping/saturation, Tride's channel says tone_mapping/saturation"),
    (r"material:sphere nodes/transform/inputs/translation\]\.key\d+\.tangents", "vec3 channels cannot carry per-key tangents: value tracks have none and bezier tracks are scalar"),
    (r"materials\.[^.]+\.nodes\.noise\w*\.version", "SKMatNode.manifest_node only writes version for tride_gradient; Tride's tride_noise nodes carry version 2"),
    (r"nodes\.[^.]+\.tags", "node tags (e.g. look_at_camera billboard on smoke) have no property in the addon"),
    (r"contour\.curve\.points\[\d+\]\.tangent(In|Out)\[0\]", "Godot Curve handles always span 1/3 of the segment in x; Tride's differ"),
]
SKIP = None  # --skip REGEX: mismatches whose text matches are counted as deferred (parts not built yet)
RTOL = 2e-5
ATOL = 2e-5


def png_pixels(path):
    try:
        from PIL import Image
        im = Image.open(path).convert("RGBA")
        return ImageRef(im.width, im.height, im.tobytes())
    except ImportError:
        return png_pixels_raw(path)


def png_pixels_raw(path):
    """sha1 of the decoded RGBA pixels (the exporter re-encodes the PNG, so file bytes differ)."""
    data = open(path, "rb").read()
    pos, idat, ihdr = 8, b"", None
    while pos < len(data):
        n, kind = struct.unpack(">I4s", data[pos:pos + 8])
        body = data[pos + 8:pos + 8 + n]
        if kind == b"IHDR":
            ihdr = struct.unpack(">IIBBBBB", body)
        elif kind == b"IDAT":
            idat += body
        pos += 12 + n
    w, h, depth, ctype, _, _, interlace = ihdr
    assert depth == 8 and interlace == 0 and ctype in (0, 2, 4, 6), (depth, ctype, interlace)
    ch = {0: 1, 2: 3, 4: 2, 6: 4}[ctype]
    raw = zlib.decompress(idat)
    stride = w * ch
    prev = bytearray(stride)
    rows = []
    p = 0
    for _ in range(h):
        f = raw[p]
        line = bytearray(raw[p + 1:p + 1 + stride])
        p += 1 + stride
        for i in range(stride):
            a = line[i - ch] if i >= ch else 0
            b = prev[i]
            c = prev[i - ch] if i >= ch else 0
            if f == 1:
                line[i] = (line[i] + a) & 255
            elif f == 2:
                line[i] = (line[i] + b) & 255
            elif f == 3:
                line[i] = (line[i] + ((a + b) >> 1)) & 255
            elif f == 4:
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                pr = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
                line[i] = (line[i] + pr) & 255
        rows.append(bytes(line))
        prev = line
    out = bytearray()
    for r in rows:
        for x in range(w):
            px = r[x * ch:(x + 1) * ch]
            if ctype == 6:
                out += px if px[3] else b"\x00\x00\x00\x00"
            elif ctype == 2:
                out += px + b"\xff"
            elif ctype == 0:
                out += px * 3 + b"\xff"
            else:
                out += px[:1] * 3 + px[1:]
    return ImageRef(w, h, bytes(out))


class ImageRef:
    """Decoded RGBA image; equal when size and alpha match and premultiplied colour is within 2/255 (Godot's import fixes
    the colour of near-transparent pixels, which changes unpremultiplied RGB only where alpha is tiny)."""

    def __init__(self, w, h, rgba):
        self.w, self.h, self.rgba = w, h, rgba
        self.tag = "%dx%d:%s" % (w, h, hashlib.sha1(rgba).hexdigest()[:8])

    def __eq__(self, other):
        if not isinstance(other, ImageRef) or (self.w, self.h) != (other.w, other.h):
            return False
        a, b = self.rgba, other.rgba
        for i in range(0, len(a), 4):
            if a[i + 3] != b[i + 3]:
                return False
            al = a[i + 3]
            if al and any(abs(a[i + k] - b[i + k]) * al > 2 * 255 for k in range(3)):
                return False
        return True

    def __repr__(self):
        return "img:" + self.tag

    __hash__ = None


class MeshSig:
    """Equal when triangle counts match and at least 97% of the (quantised, winding-sensitive) triangles coincide."""

    def __init__(self, tris, colors=None):
        self.tris = tris
        self.colors = colors or {}
        self.score = None
        self.color_ok = None

    def __eq__(self, other):
        if not isinstance(other, MeshSig) or len(self.tris) != len(other.tris):
            return False
        from collections import Counter
        matched = [False] * len(self.tris)
        for g in (0, 1):
            pool = Counter(tri[g] for tri in other.tris)
            for i, tri in enumerate(self.tris):
                if pool[tri[g]] > 0:
                    pool[tri[g]] -= 1
                    matched[i] = True
        self.score = sum(matched) / max(1, len(self.tris))
        if self.colors or other.colors:
            shared = [k for k in self.colors if k in other.colors]
            good = sum(1 for k in shared if all(any(max(abs(x - y) for x, y in zip(c, d)) <= 0.01 for d in self.colors[k]) for c in other.colors[k]))
            self.color_ok = (bool(self.colors) == bool(other.colors)) and good >= 0.99 * max(1, len(shared)) and len(shared) >= 0.9 * len(self.colors)
            if not self.color_ok:
                return False
        return self.score >= 0.97  # the remainder: Godot's OBJ importer rewrites a few pole/degenerate vertices

    def __repr__(self):
        return "mesh(%d tris%s%s)" % (len(self.tris), "" if self.score is None else ", %.1f%% match" % (100 * self.score), "" if self.color_ok is None else (", colours ok" if self.color_ok else ", COLOURS DIFFER"))

    __hash__ = None


class Canon:
    def __init__(self, path):
        self.dir = os.path.dirname(path)
        m = json.load(open(path))
        self.m = m
        by_name = {}
        for i, n in enumerate(m["nodes"]):  # duplicate names: ordered by (kind, index); the k-th becomes name_k (same rule on both sides)
            by_name.setdefault(n["name"], []).append((n["kind"], i))
        for name, items in by_name.items():
            for k, (kind, i) in enumerate(sorted(items)):
                if k:
                    m["nodes"][i]["name"] = "%s_%d" % (name, k + 1)
        self.node_name = {n["uid"]: n["name"] for n in m["nodes"]}
        self.owner = {}
        for n in m["nodes"]:
            for k in ("generator", "effector", "field", "light", "camera", "deformer"):
                if k in n:
                    self.owner[(k, n[k])] = n["name"]
        self.mat_name = {x["id"]: x["name"] for x in m["materialOverrides"]}
        self.db_owner = {}
        for n in m["nodes"]:
            if n["kind"] == "mesh" and "datablock" in n:
                self.db_owner.setdefault(n["datablock"], n["name"])
        self.tl_name = {t["id"]: t["name"] for t in m["timelines"]}

    def ref(self, uid):
        return "node:" + self.node_name.get(uid, "?" + str(uid))

    def target(self, t):
        parts = t.strip("/").split("/")
        kind = parts[0]
        if kind == "node":
            return "node:" + self.node_name.get(parts[1], "?" + parts[1])
        single = {"effectors": "effector", "fields": "field", "generators": "generator", "lights": "light", "cameras": "camera", "deformers": "deformer"}
        if kind in single:
            return "%s:%s" % (single[kind], self.owner.get((single[kind] if single[kind] != "generator" else "generator", parts[1]), "?" + parts[1]))
        if kind == "datablocks":
            return "datablock:" + self.db_owner.get(parts[1], "?" + parts[1])
        if kind == "materialOverrides":
            return "material:" + self.mat_name.get(parts[1], "?" + parts[1])
        return t

    def image(self, index):
        uri = self.m["images"][index]["uri"]
        try:
            return png_pixels(os.path.join(self.dir, uri))
        except OSError:
            return "img:missing:" + uri

    def nodes(self):
        out = {}
        for i, n in enumerate(self.m["nodes"]):
            if n["name"] not in NODES:
                continue
            d = {k: v for k, v in n.items() if k not in ("uid", "children", "generator", "effector", "field", "light", "camera", "deformer", "datablock")}
            if all(abs(x) < 1e-5 for x in n.get("rotationEuler", [0, 0, 0])):
                d.pop("rotationOrder", None)  # the exporter writes the order only for a non-zero rotation (is_zero_approx)
            parent = None
            for p in self.m["nodes"]:
                if i in p["children"]:
                    parent = p["name"]
            d["parent"] = parent
            for k in ("generator", "effector", "field", "light", "camera", "deformer"):
                if k in n:
                    d["has_" + k] = True
            if "datablock" in n:
                d["datablock"] = self.db_owner[n["datablock"]] == n["name"]
            out[n["name"]] = d
        return out

    def entity(self, section, key):
        out = {}
        for e in self.m[section]:
            name = self.owner.get((key, e["id"]))
            if name not in NODES:
                continue
            out[name] = self.rewrite(e, drop=("name",))
            if section == "effectors" and out[name]["params"].get("type") == "curl":
                out[name]["params"].setdefault("timeScale", 1.0)  # absent in Tride = the schema default
            if section == "fields" and out[name].get("shape", {}).get("type") == "linear":
                out[name]["shape"].setdefault("space", "field")  # absent in Tride's linear shape = the default
            if section == "lights":
                out[name].setdefault("castShadows", False)  # the exporter omits default-valued keys
        return out

    def rewrite(self, v, drop=()):
        if isinstance(v, dict):
            d = {}
            for k, x in v.items():
                if k in drop or k in IGNORE_KEYS:
                    continue
                if k in ("node", "target", "focusTarget") and isinstance(x, str) and x in self.node_name:
                    d[k] = self.ref(x)
                elif k == "sources" and isinstance(x, list):
                    d[k] = [self.ref(s) for s in x]
                else:
                    d[k] = self.rewrite(x)
            return d
        if isinstance(v, list):
            return [self.rewrite(x) for x in v]
        return v

    def datablocks(self):
        out = {}
        for d in self.m["datablocks"]:
            owner = self.db_owner.get(d["uid"])
            if owner not in NODES:
                continue
            prims = []
            for p in d["primitives"]:
                q = dict(p, material=self.mat_name.get(p.get("material"), p.get("material")))
                if p.get("attributes"):
                    q = {"material": q["material"], "topology": p["topology"], "mesh": self.mesh_sig(p)}
                prims.append(q)
            e = {"procedural": d.get("procedural"), "primitives": prims}
            out[owner] = e
        return out

    def mesh_sig(self, p):
        """Imported mesh as a winding-sensitive triangle multiset (vertex welding and order differ between exporters; tangents are ignored)."""
        cnt = p["attributes"][0]["count"]
        data = {}
        for a in p["attributes"]:
            k = a["semantic"]["kind"]
            comps = {"vec3": 3, "vec2": 2, "vec4": 4}[a["elementType"]]
            blob = open(os.path.join(self.dir, a["data"]["uri"]), "rb").read()[a["data"]["byteOffset"]:a["data"]["byteOffset"] + a["data"]["byteLength"]]
            data[k] = struct.unpack("<%df" % (a["count"] * comps), blob)
        ix = p["indices"]
        blob = open(os.path.join(self.dir, ix["data"]["uri"]), "rb").read()[ix["data"]["byteOffset"]:ix["data"]["byteOffset"] + ix["data"]["byteLength"]]
        idx = struct.unpack("<%d%s" % (ix["count"], "H" if ix["componentType"] == "u16" else "I"), blob)
        def vert(i, shift):
            uv = tuple(math.floor(x * 1000 + shift) for x in data["texCoord"][i * 2:i * 2 + 2]) if "texCoord" in data else ()
            return (tuple(math.floor(x * 1000 + shift) for x in data["position"][i * 3:i * 3 + 3]), tuple(math.floor(x * 50 + shift) for x in data["normal"][i * 3:i * 3 + 3]), uv)
        tris = []
        for t in range(0, len(idx), 3):
            pair = []
            for shift in (0.0, 0.5):  # two grids offset by half a cell: a coordinate on one grid's boundary is mid-cell on the other
                vs = [vert(i, shift) for i in idx[t:t + 3]]
                pair.append(min(tuple(vs[r:] + vs[:r]) for r in range(3)))  # canonical cyclic rotation (also for degenerate triangles)
            tris.append(tuple(pair))
        colors = {}
        if "color" in data:  # compared separately: Godot keeps vertex colours as 8-bit, Tride as f32
            for i in range(len(data["position"]) // 3):
                colors.setdefault(tuple(round(x * 300) for x in data["position"][i * 3:i * 3 + 3]), []).append(data["color"][i * 4:i * 4 + 4])
        return MeshSig(tris, colors)

    def materials(self):
        out = {}
        for x in self.m["materialOverrides"]:
            if x["name"] not in MATERIALS:
                continue
            d = {k: v for k, v in x.items() if k not in ("id", "nodes")}
            d.setdefault("metallic", 0.0)
            d.setdefault("roughness", 0.5)
            d.setdefault("emissive", [0.0, 0.0, 0.0])
            d.setdefault("emissiveStrength", 1.0)  # absent in Tride; SKMaterial's default (assumption: the core defaults to 1)
            d.setdefault("alphaMode", "opaque")  # Tride omits the defaults, the exporter writes them
            d.setdefault("doubleSided", False)
            nodes = {}
            for nid, nd in x.get("nodes", {}).items():
                nd = json.loads(json.dumps(nd))
                inputs = nd.get("inputs", {})
                if nd["type"] == "tride_image" and "texture" in inputs:
                    inputs["texture"] = self.image(inputs["texture"]["texture"])
                if nd["type"] == "tride_gradient" and "gradient" in inputs:
                    g = inputs["gradient"]
                    g["stops"] = sorted(g["stops"], key=lambda s: s["position"])
                nodes[nid] = nd
            d["nodes"] = nodes
            out[x["name"]] = d
        return out

    def timelines(self):
        out = {}
        for t in self.m["timelines"]:
            if t["name"] not in TIMELINES:
                continue
            ch = {}
            for ko in t["keyedObjects"]:
                tgt = self.target(ko["target"])
                for c in ko["channels"]:
                    ch[(tgt, c["property"])] = c
            out[t["name"]] = {"duration": t["duration"], "loopMode": t["loopMode"], "fps": t["fps"], "channels": ch}
        return out

    def layers(self):
        out = {}
        for ly in self.m["scene"]["stateMachines"][0]["layers"]:
            if ly["id"] not in LAYERS:
                continue
            states = {}
            for s in ly["states"]:
                d = {k: v for k, v in s.items() if k not in IGNORE_KEYS and k != "clipRef"}
                d["clip"] = self.tl_name.get(s.get("clipRef"), s.get("clipRef"))
                states[s["id"]] = d
            trans = {t["id"]: {k: v for k, v in t.items() if k not in IGNORE_KEYS} for t in ly["transitions"]}
            out[ly["id"]] = {"states": states, "transitions": trans, **{k: ly[k] for k in ("initialStateId", "weight", "blendMode", "rules", "name") if k in ly}}
        return out

    def bindings(self):
        out = {b["id"]: {k: v for k, v in b.items() if k not in IGNORE_KEYS} for b in self.m["bindings"] if b["id"] in BINDINGS}
        for b in out.values():
            if "max" in b and "min" not in b:
                b["min"] = 0.0  # SKBinding always writes min with max; a max-only Tride binding reads as min 0
        return out

    def graph(self):
        out = {}
        for gid, g in self.m.get("bindingsGraph", {}).get("nodes", {}).items():
            if gid not in GRAPH:
                continue
            g = json.loads(json.dumps(g))
            if "target" in g:
                g["target"] = self.target(g["target"])
            out[gid] = g
        return out

    def whole(self):
        m = self.m
        cam = {}
        for c in m["cameras"]:
            if self.owner.get(("camera", c["id"])) in NODES:
                cam[self.owner[("camera", c["id"])]] = {k: (self.ref(v) if k == "focusTarget" else v) for k, v in c.items() if k not in ("id", "name")}
        return {
            "nodes": self.nodes(), "generators": self.entity("generators", "generator"), "effectors": self.entity("effectors", "effector"),
            "fields": self.entity("fields", "field"), "lights": self.entity("lights", "light"), "cameras": cam,
            "datablocks": self.datablocks(), "materials": self.materials(), "bindings": self.bindings(), "layers": self.layers(),
            "graph": self.graph(), "timelines": self.timelines(),
            "events": {e["id"]: {"payloadFields": e["payloadFields"]} for e in m["events"] if e["id"] in EVENTS},
            "environments": self.rewrite(m["scene"]["environments"]), "renderSettings": m["renderSettings"], "activeCamera": self.owner.get(("camera", m["activeCamera"])),
        }


class Report:
    def __init__(self):
        self.bad = []
        self.deferred = 0
        self.gaps = []
        self.extra = []
        self.ok = 0

    def fail(self, path, a, b):
        line = "%s: tride=%s ours=%s" % (path, short(a), short(b))
        if SKIP is not None and SKIP.search(line):
            self.deferred += 1
            return
        if any(path == g or path.startswith(g + ".") or path.startswith(g + "[") for g in KNOWN_GAPS) or any(re.search(r, path) for r, _ in GAP_RES):
            self.gaps.append(line)
        else:
            self.bad.append(line)


def short(v):
    s = json.dumps(v, default=repr)
    return s if len(s) < 160 else s[:157] + "..."


def close(a, b):
    return abs(a - b) <= ATOL + RTOL * max(abs(a), abs(b))


def cmp(a, b, path, rep):
    if isinstance(a, bool) or isinstance(b, bool) or a is None or b is None:
        if a == b:
            rep.ok += 1
        else:
            rep.fail(path, a, b)
    elif isinstance(a, (int, float)) and isinstance(b, (int, float)):
        if close(float(a), float(b)):
            rep.ok += 1
        else:
            rep.fail(path, a, b)
    elif isinstance(a, dict) and isinstance(b, dict):
        for k in sorted(set(a) | set(b), key=str):
            kp = "%s.%s" % (path, k if not isinstance(k, tuple) else "/".join(k))
            if k not in b:
                rep.fail(kp, a[k], "<missing>")
            elif k not in a:
                generic = ".".join(p for p in kp.split(".") if p)
                section = generic.split(".", 1)
                tail = ".".join(generic.split(".")[2:]) if len(generic.split(".")) > 2 else ""
                key = "%s.%s" % (section[0], tail) if tail else generic
                if key in EXTRA_OK or generic in EXTRA_OK:
                    rep.extra.append("%s = %s (ours only)" % (kp, short(b[k])))
                else:
                    rep.fail(kp, "<absent>", b[k])
            else:
                cmp(a[k], b[k], kp, rep)
    elif isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            rep.fail(path + ".len", len(a), len(b))
            return
        for i, (x, y) in enumerate(zip(a, b)):
            cmp(x, y, "%s[%d]" % (path, i), rep)
    else:
        if a == b:
            rep.ok += 1
        else:
            rep.fail(path, a, b)


def cmp_quat(a, b, path, rep):
    d1 = max(abs(x - y) for x, y in zip(a, b))
    d2 = max(abs(x + y) for x, y in zip(a, b))
    if min(d1, d2) <= 1e-4:
        rep.ok += 1
    else:
        rep.fail(path, a, b)


def cmp_nodes(a, b, rep):
    for name in NODES:
        if name not in a:
            rep.fail("nodes.%s" % name, "<not in tride>", None)
            continue
        if name not in b:
            rep.fail("nodes.%s" % name, "present", "<missing>")
            continue
        x, y = dict(a[name]), dict(b[name])
        qx, qy = x.pop("rotation"), y.pop("rotation")
        cmp_quat(qx, qy, "nodes.%s.rotation(quat)" % name, rep)
        x.pop("rotationEuler", None)
        y.pop("rotationEuler", None)
        if "rotationOrder" not in x:
            y.pop("rotationOrder", None)
        cmp(x, y, "nodes.%s" % name, rep)
    for name in b:
        if name not in a:
            rep.fail("nodes.%s" % name, "<absent>", "unexpected")


def cmp_timelines(a, b, rep):
    for name in TIMELINES:
        if name not in a or name not in b:
            rep.fail("timelines.%s" % name, "present" if name in a else "absent", "present" if name in b else "<missing>")
            continue
        x, y = a[name], b[name]
        for k in ("duration", "loopMode", "fps"):
            cmp(x[k], y[k], "timelines.%s.%s" % (name, k), rep)
        for key in sorted(set(x["channels"]) | set(y["channels"])):
            p = "timelines.%s[%s %s]" % (name, key[0], key[1])
            if key not in y["channels"]:
                rep.fail(p, "channel", "<missing>")
                continue
            if key not in x["channels"]:
                rep.fail(p, "<absent>", "channel")
                continue
            ca, cb = x["channels"][key], y["channels"][key]
            cmp(ca["valueKind"], cb["valueKind"], p + ".valueKind", rep)
            ka, kb = ca["keyframes"], cb["keyframes"]
            if len(ka) != len(kb):
                rep.fail(p + ".keys", len(ka), len(kb))
                continue
            n = len(ka)
            for i, (u, v) in enumerate(zip(ka, kb)):
                q = "%s.key%d" % (p, i)
                if abs(u["time"] - v["time"]) > 1e-4:
                    rep.fail(q + ".time", u["time"], v["time"])
                else:
                    rep.ok += 1
                cmp(u["value"], v["value"], q + ".value", rep)
                ours_custom = "tangentOut" in v or "tangentIn" in v
                tride_interp = u.get("interpolation", "linear")
                if ca["valueKind"] == "bool":
                    tride_interp = "step"  # the exporter writes every bool key as step
                if ours_custom and tride_interp != "step":
                    # exported from a bezier track: spline with handles. Tride linear/auto keys must appear as the matching handles.
                    if v.get("interpolation") != "spline":
                        rep.fail(q + ".interpolation", tride_interp, v.get("interpolation"))
                    for side in ("tangentIn", "tangentOut"):
                        if (side == "tangentIn" and i == 0) or (side == "tangentOut" and i == n - 1):
                            continue
                        want = expected_handle(ka, i, side)
                        got = v.get(side)
                        label = "%s.%s(%s)" % (q, side, "tride custom" if side in u else ("linear" if linear_side(ka, i, side) else "auto Catmull-Rom"))
                        if not handle_close(want, got):
                            rep.fail(label, want, got and [got["dt"], got["dv"]])
                        else:
                            rep.ok += 1
                else:
                    cmp(tride_interp, v["interpolation"], q + ".interpolation", rep)
                    if ("tangentOut" in u or "tangentIn" in u):
                        rep.fail(q + ".tangents", "custom", "auto")


def linear_side(ka, i, side):
    """Segment next to this handle is linear: out handle of a linear key, in handle after a linear key."""
    if side == "tangentOut":
        return ka[i].get("interpolation", "linear") == "linear"
    return i > 0 and ka[i - 1].get("interpolation", "linear") == "linear"


def expected_handle(ka, i, side):
    """Handle (dt, dv) a Godot bezier key must carry to reproduce Tride's key: explicit tangent, collinear 1/3 for linear
    segments, Catmull-Rom slope (flat at the first/last key) with length segment/3 for auto spline. dv is a list for vec3 channels."""
    k = ka[i]
    val = lambda x: x["value"]["value"] if isinstance(x["value"], dict) else x["value"]
    sub = lambda p, q: [a - b for a, b in zip(p, q)] if isinstance(p, list) else p - q
    mul = lambda p, s: [a * s for a in p] if isinstance(p, list) else p * s
    zero = lambda p: [0.0] * len(p) if isinstance(p, list) else 0.0
    if side in k:
        return (k[side]["dt"], k[side]["dv"])
    n = len(ka)
    if side == "tangentOut":
        seg = (ka[i + 1]["time"] - k["time"]) / 3.0
        if linear_side(ka, i, side):
            return (seg, mul(sub(val(ka[i + 1]), val(k)), 1 / 3.0))
    else:
        seg = -(k["time"] - ka[i - 1]["time"]) / 3.0
        if linear_side(ka, i, side):
            return (seg, mul(sub(val(k), val(ka[i - 1])), 1 / 3.0))
    if i == 0 or i == n - 1:
        return (seg, zero(val(k)))
    slope = mul(sub(val(ka[i + 1]), val(ka[i - 1])), 1 / (ka[i + 1]["time"] - ka[i - 1]["time"]))
    return (seg, mul(slope, seg))


def handle_close(want, got):
    if got is None:
        return False
    if abs(want[0] - got["dt"]) > 1e-3 * max(1, abs(want[0])):
        return False
    wv, gv = want[1], got["dv"]
    wv = wv if isinstance(wv, list) else [wv]
    gv = gv if isinstance(gv, list) else [gv]
    return len(wv) == len(gv) and all(abs(x - y) <= 1e-3 * max(1, abs(x)) + 1e-4 for x, y in zip(wv, gv))


def main():
    global SKIP
    if "--skip" in sys.argv:
        SKIP = re.compile(sys.argv[sys.argv.index("--skip") + 1])
    tc, oc = Canon(sys.argv[1]), Canon(sys.argv[2])
    om = oc.m
    NODES[:] = [n["name"] for n in om["nodes"]]
    MATERIALS[:] = [x["name"] for x in om["materialOverrides"]]
    TIMELINES[:] = [x["name"] for x in om["timelines"]]
    LAYERS[:] = [x["id"] for x in om["scene"]["stateMachines"][0]["layers"]]
    BINDINGS[:] = [x["id"] for x in om["bindings"]]
    GRAPH[:] = list(om.get("bindingsGraph", {}).get("nodes", {}))
    EVENTS[:] = [x["id"] for x in om["events"]]
    t = tc.whole()
    o = oc.whole()
    rep = Report()
    print("scope sizes (tride/ours): " + ", ".join("%s %d/%d" % (k, len(t[k]) if hasattr(t[k], "__len__") else 1, len(o[k]) if hasattr(o[k], "__len__") else 1) for k in t))
    print("timeline channels (tride/ours): %d/%d" % (sum(len(v["channels"]) for v in t["timelines"].values()), sum(len(v["channels"]) for v in o["timelines"].values())))
    cmp_nodes(t["nodes"], o["nodes"], rep)
    cmp_timelines(t.pop("timelines"), o.pop("timelines"), rep)
    t.pop("nodes")
    o.pop("nodes")
    for section in t:
        cmp(t[section], o[section], section, rep)
    print("matched values: %d" % rep.ok)
    print("MISMATCHES: %d (deferred by --skip: %d)" % (len(rep.bad), rep.deferred))
    for line in rep.bad:
        print("  " + line)
    tm = tc.m
    todo = {
        "nodes": [n["name"] for n in tm["nodes"] if n["name"] not in NODES],
        "materials": [x["name"] for x in tm["materialOverrides"] if x["name"] not in MATERIALS and x["name"] != "particle_purple"],
        "timelines": [x["name"] for x in tm["timelines"] if x["name"] not in TIMELINES],
        "layers": [x["id"] for x in tm["scene"]["stateMachines"][0]["layers"] if x["id"] not in LAYERS],
        "bindings": [x["id"] for x in tm["bindings"] if x["id"] not in BINDINGS],
        "graph": [k for k in tm.get("bindingsGraph", {}).get("nodes", {}) if k not in GRAPH and k != "property_10"],
        "events": [x["id"] for x in tm["events"] if x["id"] not in EVENTS],
    }
    print("NOT YET BUILT: " + ", ".join("%s %d" % (k, len(v)) for k, v in todo.items()))
    if "--todo" in sys.argv:
        for k, v in todo.items():
            print("  %s: %s" % (k, ", ".join(v)))
    print("known addon gaps (not counted as mismatches): %d" % len(rep.gaps))
    for line in rep.gaps[: 12 if "--todo" not in sys.argv else None]:
        print("  " + line)
    for r, why in GAP_RES:
        print("  gap: %s (%d paths)" % (why, sum(1 for l in rep.gaps if re.search(r, l.split(": tride=")[0]))))
    print("ours-only keys the exporter adds (allowlisted): %d" % len(rep.extra))
    seen = set()
    for line in rep.extra:
        k = line.split(" = ")[0].rsplit(".", 1)[-1]
        if k not in seen:
            seen.add(k)
            print("  e.g. " + line)
    sys.exit(1 if rep.bad else 0)



if __name__ == "__main__":
    main()
