#!/usr/bin/env python3
"""Writes shaders/manifest/descriptor_indexing_sets.toml: the GLSL programs of the matrix cases of `dEQP-VK.descriptor_indexing`.

Upstream (`vktDescriptorSetsIndexingTests.cpp`, `descriptorIndexingDescriptorSetsCreateTests`) builds one vertex and one fragment shader - or one
compute shader for storage images - per case from `CommonDescriptorInstance::getShaderSource`; this restates that function and the case loops.
The `*_minNonUniform` cases use SPIR-V assembly that `getShaderAsm` appends to a stringstream: the function is read from the vendored C++ and
interpreted here (a `switch`, `if (flag)` and `s << "text"` is all it contains), so the assembly is upstream's text and nothing is retyped.

    python3 hodow_cts/scripts/gen_descriptor_indexing_sets_manifest.py [--cpp <vktDescriptorSetsIndexingTests.cpp>]

A pure text generator: no glslang and no cargo.
"""

import argparse
import json
import re
from pathlib import Path

CRATE = Path(__file__).resolve().parent.parent
OUT = CRATE / "shaders" / "manifest" / "descriptor_indexing_sets.toml"
UPSTREAM_CPP = (
    CRATE
    / "upstream"
    / "external"
    / "vulkancts"
    / "modules"
    / "vulkan"
    / "descriptor_indexing"
    / "vktDescriptorSetsIndexingTests.cpp"
)
ASM_TEMPLATE = "descriptor_indexing/sets_asm_{}.asm"

WRITES_TEMPLATE = "descriptor_indexing/sets_vert_writes.vert"

SAMPLER, COMBINED, SAMPLED, STORAGE_IMAGE, UNIFORM_TEXEL, STORAGE_TEXEL = 0, 1, 2, 3, 4, 5
UNIFORM_BUFFER, STORAGE_BUFFER, UNIFORM_BUFFER_DYNAMIC, STORAGE_BUFFER_DYNAMIC, INPUT_ATTACHMENT = 6, 7, 8, 9, 10

BINDING_TEST_OBJECT, BINDING_ADDITIONAL, BINDING_DESCRIPTOR_ENUMERATOR = 0, 1, 2

MINIMAL_COUNT = {
    SAMPLER: 16,
    COMBINED: 16,
    SAMPLED: 16,
    STORAGE_IMAGE: 4,
    UNIFORM_TEXEL: 16,
    STORAGE_TEXEL: 4,
    UNIFORM_BUFFER: 12,
    STORAGE_BUFFER: 4,
    UNIFORM_BUFFER_DYNAMIC: 12,
    STORAGE_BUFFER_DYNAMIC: 4,
    INPUT_ATTACHMENT: 4,
}

CASES_AFTER_BIND_AND_LOOP = [
    ("storage_buffer", STORAGE_BUFFER),
    ("storage_texel_buffer", STORAGE_TEXEL),
    ("uniform_texel_buffer", UNIFORM_TEXEL),
    ("storage_image", STORAGE_IMAGE),
    ("sampler", SAMPLER),
    ("sampled_image", SAMPLED),
    ("combined_image_sampler", COMBINED),
    ("uniform_buffer", UNIFORM_BUFFER),
    ("storage_buffer_dynamic", STORAGE_BUFFER_DYNAMIC),
    ("uniform_buffer_dynamic", UNIFORM_BUFFER_DYNAMIC),
    ("input_attachment", INPUT_ATTACHMENT),
]

CASES_NO_RUNTIME_ARRAY = [
    ("storage_buffer", STORAGE_BUFFER),
    ("storage_texel_buffer", STORAGE_TEXEL),
    ("uniform_texel_buffer", UNIFORM_TEXEL),
    ("uniform_buffer", UNIFORM_BUFFER),
    ("combined_image_sampler", COMBINED),
    ("storage_image", STORAGE_IMAGE),
]

VERTEX_PROLOG = (
    "layout(location = 0) in  vec4  in_position;    \n"
    "layout(location = 1) in  vec2  in_normalpos;    \n"
    "layout(location = 2) in  ivec4 index;            \n"
    "layout(location = 0) out vec2  normalpos;        \n"
    "layout(location = 1) out int   rIndex;            \n"
    "layout(location = 2) out int   gIndex;            \n"
    "void main(void)                                \n"
    "{                                                \n"
    "    gl_PointSize = 0.2f;                        \n"
    "    normalpos = in_normalpos;                    \n"
    "    gl_Position = in_position;                    \n"
    "    rIndex = index.x;                            \n"
    "    gIndex = index.y;                            \n"
)
FRAGMENT_PROLOG = (
    "layout(location = 0) out vec4     FragColor;    \n"
    "layout(location = 0) in flat vec2 normalpos;    \n"
    "layout(location = 1) in flat int  rIndex;        \n"
    "layout(location = 2) in flat int  gIndex;        \n"
    "void main(void)                                \n"
    "{                                                \n"
)
COMPUTE_PROLOG = (
    "layout(constant_id=0) const int local_size_x_val = 1;                \n"
    "layout(constant_id=1) const int local_size_y_val = 1;                \n"
    "layout(constant_id=2) const int local_size_z_val = 1;                \n"
    "layout(local_size_x_id=0,local_size_y_id=1,local_size_z_id=2) in;    \n"
    "void main(void)                                                    \n"
    "{                                                                    \n"
)
EPILOG = "}                                            \n"


def perform_writes_in_vertex(descriptor_type):
    return descriptor_type in (STORAGE_BUFFER, STORAGE_BUFFER_DYNAMIC, STORAGE_TEXEL)


def color_access(descriptor_type, index, uses_mip_maps):
    """`getColorAccess`"""
    if descriptor_type in (UNIFORM_BUFFER, UNIFORM_BUFFER_DYNAMIC):
        return f"data[nonuniformEXT({index})].c"
    if descriptor_type in (STORAGE_BUFFER, STORAGE_BUFFER_DYNAMIC):
        return f"data[nonuniformEXT({index})].cold"
    if descriptor_type == INPUT_ATTACHMENT:
        return f"subpassLoad(data[nonuniformEXT({index})]).rgba"
    if descriptor_type == UNIFORM_TEXEL:
        return f"texelFetch(data[nonuniformEXT({index})], 0)"
    if descriptor_type == STORAGE_TEXEL:
        return f"imageLoad(data[nonuniformEXT({index})], 0)"
    if descriptor_type == SAMPLER:
        if uses_mip_maps:
            return f"textureLod(nonuniformEXT(sampler2D(tex, data[{index}])), normalpos, 1)"
        return f"texture(   nonuniformEXT(sampler2D(tex, data[{index}])), normalpos   )"
    if descriptor_type == SAMPLED:
        if uses_mip_maps:
            return (
                f"textureLod( nonuniformEXT(sampler2D(data[{index}], samp)), vec2(0,0), "
                f"textureQueryLevels(nonuniformEXT(sampler2D(data[{index}], samp)))-1)"
            )
        return f"texture(    nonuniformEXT(sampler2D(data[{index}], samp)), vec2(0,0)   )"
    if descriptor_type == COMBINED:
        if uses_mip_maps:
            return (
                f"textureLod( data[nonuniformEXT({index})], uvec2(0,0), "
                f"textureQueryLevels(data[nonuniformEXT({index})])-1)"
            )
        return f"texture(    data[nonuniformEXT({index})], uvec2(0,0)   )"
    raise SystemExit(f"descriptor type {descriptor_type} has no colour access")


def fragment_loop_source(access1, access2):
    """`getFragmentLoopSource`"""
    return (
        "  vec4 sumClr1 = vec4(0,0,0,0);        \n"
        "  vec4 sumClr2 = vec4(0,0,0,0);        \n"
        "  for (int i = pc.lowerBound; i < pc.upperBound; ++i)    \n"
        "  {\n"
        "    int loopIdx = texelFetch(iter, i).x;                \n"
        f"    sumClr1 += {access2} + {access1};    \n"
        f"    sumClr2 += {access2};                        \n"
        "  }\n"
        "  FragColor = vec4(((sumClr1 - sumClr2) / float(pc.upperBound - pc.lowerBound)).rgb, 1);    \n"
    )


def shader_source(stage, descriptor_type, calculate_in_loop, uses_mip_maps, uses_runtime_array, allow_vertex_storing):
    """`CommonDescriptorInstance::getShaderSource`"""
    s = "#version 450\n\n"
    s += "#extension GL_EXT_nonuniform_qualifier : require    \n"

    if calculate_in_loop:
        s += "layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;\n"
        s += f"layout(set=1,binding={BINDING_DESCRIPTOR_ENUMERATOR}) uniform isamplerBuffer iter;    \n"

    decl_type = {
        STORAGE_BUFFER: "buffer Data { vec4 cnew, cold; }",
        STORAGE_BUFFER_DYNAMIC: "buffer Data { vec4 cnew, cold; }",
        UNIFORM_BUFFER: "uniform Data { vec4 c; }",
        UNIFORM_BUFFER_DYNAMIC: "uniform Data { vec4 c; }",
        STORAGE_TEXEL: "uniform imageBuffer",
        UNIFORM_TEXEL: "uniform samplerBuffer",
        INPUT_ATTACHMENT: "uniform subpassInput",
        SAMPLER: "uniform sampler",
        SAMPLED: "uniform texture2D",
        COMBINED: "uniform sampler2D",
        STORAGE_IMAGE: "uniform uimage2D",
    }[descriptor_type]

    extra_layout = {
        STORAGE_TEXEL: "rgba32f,",
        INPUT_ATTACHMENT: "input_attachment_index=1,",
        STORAGE_IMAGE: "r32ui,",
    }.get(descriptor_type, "")

    if descriptor_type != INPUT_ATTACHMENT or stage == "frag":
        s += f"layout({extra_layout}set=0, binding = {BINDING_TEST_OBJECT}) {decl_type}"
        if uses_runtime_array:
            s += " data[];\n"
        else:
            s += f" data[{MINIMAL_COUNT[descriptor_type]}];\n"

    if descriptor_type == SAMPLER:
        s += f"layout(set=0,binding={BINDING_ADDITIONAL}) uniform texture2D tex;\n"
    elif descriptor_type == SAMPLED:
        s += f"layout(set=0,binding={BINDING_ADDITIONAL}) uniform sampler samp;\n"
    elif descriptor_type == STORAGE_IMAGE:
        s += f"layout(r32ui,set=0,binding={BINDING_ADDITIONAL}) uniform uimage2D idxs;\n"

    s += {"vert": VERTEX_PROLOG, "frag": FRAGMENT_PROLOG, "comp": COMPUTE_PROLOG}[stage]

    if stage == "vert":
        if allow_vertex_storing:
            if descriptor_type in (STORAGE_BUFFER, STORAGE_BUFFER_DYNAMIC):
                s += "  if (gIndex != 0) data[nonuniformEXT(gIndex)].cnew = data[nonuniformEXT(rIndex)].cold;    \n"
            elif descriptor_type == STORAGE_TEXEL:
                s += (
                    "  if (gIndex != 0) imageStore(data[nonuniformEXT(gIndex)], 1, "
                    "imageLoad(data[nonuniformEXT(rIndex)], 0));    \n"
                )
    elif stage == "frag":
        if calculate_in_loop:
            s += fragment_loop_source(
                color_access(descriptor_type, "rIndex", uses_mip_maps),
                color_access(descriptor_type, "loopIdx", uses_mip_maps),
            )
        else:
            s += "  FragColor = " + color_access(descriptor_type, "rIndex", uses_mip_maps) + ";\n"
    elif calculate_in_loop:
        s += (
            "  const int totalAdds = pc.upperBound - pc.lowerBound;\n"
            "  const int totalInvs = int(gl_WorkGroupSize.x);\n"
            "  // Round number up so we never fall short in the number of additions\n"
            "  const int addsPerInv = (totalAdds + totalInvs - 1) / totalInvs;\n"
            "  const int baseAdd = int(gl_LocalInvocationID.x) * addsPerInv;\n"
            "  for (int i = 0; i < addsPerInv; ++i) {\n"
            "    const int addIdx = i + baseAdd + pc.lowerBound;\n"
            "    if (addIdx < pc.upperBound) {\n"
            "      imageAtomicAdd(data[nonuniformEXT(texelFetch(iter, addIdx).x)], ivec2(0, 0), 1);\n"
            "    }\n"
            "  }\n"
        )
    else:
        s += (
            "  const int xCoord = int(gl_WorkGroupID.x * gl_WorkGroupSize.x + gl_LocalInvocationID.x);\n"
            "  const int yCoord = int(gl_WorkGroupID.y);\n"
            "  uvec4 c = imageLoad(idxs, ivec2(xCoord, yCoord));\n"
            "  imageAtomicAdd( data[nonuniformEXT(c.r)], ivec2(0, 0), 1);\n"
        )
    return s + EPILOG


# --- getShaderAsm ---------------------------------------------------------------------------------------------------------------------------

TOKEN_RE = re.compile(r'"(?:\\.|[^"\\])*"|<<|[A-Za-z_][A-Za-z0-9_.]*|\d+|[{}();:,&*=<>!+\-]')


def tokenize(text):
    text = re.sub(r"//[^\n]*", "", text)
    return TOKEN_RE.findall(text)


class AsmParser:
    """The statements of `getShaderAsm`: `switch`, `if`/`else`, `s << ...;`, `break;` and `TCU_THROW(...);`."""

    def __init__(self, tokens):
        self.tokens = tokens
        self.pos = 0

    def peek(self):
        return self.tokens[self.pos] if self.pos < len(self.tokens) else None

    def take(self, expected=None):
        token = self.tokens[self.pos]
        if expected is not None and token != expected:
            raise SystemExit(f"getShaderAsm: expected {expected!r}, found {token!r} at token {self.pos}")
        self.pos += 1
        return token

    def block(self):
        self.take("{")
        statements = []
        while self.peek() != "}":
            statements.append(self.statement())
        self.take("}")
        return ("block", statements)

    def statement(self):
        token = self.peek()
        if token == "{":
            return self.block()
        if token == "switch":
            self.take()
            self.take("(")
            expression = self.take()
            self.take(")")
            self.take("{")
            cases = []
            while self.peek() != "}":
                labels = []
                while self.peek() in ("case", "default"):
                    if self.take() == "case":
                        labels.append(self.take())
                    else:
                        labels.append("default")
                    self.take(":")
                body = []
                while self.peek() not in ("case", "default", "}"):
                    body.append(self.statement())
                cases.append((labels, body))
            self.take("}")
            return ("switch", expression, cases)
        if token == "if":
            self.take()
            self.take("(")
            condition = self.take()
            self.take(")")
            then = self.statement()
            otherwise = None
            if self.peek() == "else":
                self.take()
                otherwise = self.statement()
            return ("if", condition, then, otherwise)
        if token == "break":
            self.take()
            self.take(";")
            return ("break",)
        if token == "TCU_THROW":
            while self.take() != ";":
                pass
            return ("throw",)
        if token == "s":
            self.take()
            parts = []
            while self.peek() == "<<":
                self.take()
                part = self.take()
                if part.startswith('"'):
                    while self.peek() and self.peek().startswith('"'):
                        part = part[:-1] + self.take()[1:]
                parts.append(part)
            self.take(";")
            return ("emit", parts)
        raise SystemExit(f"getShaderAsm: unexpected token {token!r} at {self.pos}")


class AsmThrow(Exception):
    pass


class AsmBreak(Exception):
    pass


BINDINGS = {"BINDING_TestObject": "0", "BINDING_Additional": "1", "BINDING_DescriptorEnumerator": "2"}
STAGE_NAMES = {
    "vert": "VK_SHADER_STAGE_VERTEX_BIT",
    "frag": "VK_SHADER_STAGE_FRAGMENT_BIT",
    "comp": "VK_SHADER_STAGE_COMPUTE_BIT",
}
TYPE_NAMES = {
    SAMPLER: "VK_DESCRIPTOR_TYPE_SAMPLER",
    COMBINED: "VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER",
    SAMPLED: "VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE",
    STORAGE_IMAGE: "VK_DESCRIPTOR_TYPE_STORAGE_IMAGE",
    UNIFORM_TEXEL: "VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER",
    STORAGE_TEXEL: "VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER",
    UNIFORM_BUFFER: "VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER",
    STORAGE_BUFFER: "VK_DESCRIPTOR_TYPE_STORAGE_BUFFER",
}


def run_asm(statement, env, out):
    kind = statement[0]
    if kind == "block":
        for inner in statement[1]:
            run_asm(inner, env, out)
    elif kind == "emit":
        for part in statement[1]:
            out.append(BINDINGS[part] if part in BINDINGS else json.loads(part))
    elif kind == "if":
        if env[statement[1]]:
            run_asm(statement[2], env, out)
        elif statement[3] is not None:
            run_asm(statement[3], env, out)
    elif kind == "break":
        raise AsmBreak
    elif kind == "throw":
        raise AsmThrow
    elif kind == "switch":
        value = env[statement[1]]
        chosen = None
        for labels, body in statement[2]:
            if value in labels:
                chosen = body
                break
        if chosen is None:
            chosen = next((body for labels, body in statement[2] if "default" in labels), None)
        try:
            for inner in chosen or []:
                run_asm(inner, env, out)
        except AsmBreak:
            pass
    else:
        raise SystemExit(f"getShaderAsm: unknown statement {kind}")


def load_asm_function(cpp_path):
    text = Path(cpp_path).read_text(encoding="utf-8")
    start = text.index("std::string CommonDescriptorInstance::getShaderAsm(")
    body_start = text.index("{", start)
    body_end = text.index("return s.str();", body_start)
    body = text[body_start + 1 : body_end].replace("std::stringstream s;", "")
    tokens = tokenize(body)
    parser = AsmParser(tokens)
    statements = []
    while parser.peek() is not None:
        statements.append(parser.statement())
    return ("block", statements)


def shader_asm(function, stage, descriptor_type, uses_mip_maps, allow_vertex_storing):
    """`CommonDescriptorInstance::getShaderAsm`, or None where upstream throws (a stage the type does not use)"""
    env = {
        "shaderType": STAGE_NAMES[stage],
        "testCaseParams.descriptorType": TYPE_NAMES[descriptor_type],
        "testCaseParams.usesMipMaps": uses_mip_maps,
        "allowVertexStoring": allow_vertex_storing,
    }
    out = []
    try:
        run_asm(function, env, out)
    except AsmThrow:
        return None
    return "".join(out)


def toml_case(
    name,
    descriptor_type,
    update_after_bind,
    calculate_in_loop,
    uses_mip_maps,
    uses_runtime_array,
    lifetime_check,
    asm_function=None,
):
    const = name.upper()  # minNonUniform names have mixed case
    args = (descriptor_type, calculate_in_loop, uses_mip_maps, uses_runtime_array)
    programs, derived = [], []

    def add(program, stage, text):
        if asm_function is not None:
            template = ASM_TEMPLATE.format(program)
            programs.append(
                f'{{ name = "{program}", template = "{template}", stage = "asm", spirv_version = "spirv1.4" }}'
            )
            derived.append(f"source_{program} = {json.dumps(repr(text))}")
            return
        template = WRITES_TEMPLATE if program == "vert_writes" else f"glsl/source.{stage}"
        programs.append(f'{{ name = "{program}", template = "{template}", stage = "{stage}" }}')
        derived.append(f"source_{program} = {json.dumps(repr(text))}")

    min_non_uniform = asm_function is not None

    def asm_text(stage, allow_vertex_storing):
        text = shader_asm(asm_function, stage, descriptor_type, uses_mip_maps, allow_vertex_storing)
        if not text:
            raise SystemExit(f"{name}: getShaderAsm gives no {stage} shader")
        return text

    if min_non_uniform:
        if descriptor_type == STORAGE_IMAGE:
            add("comp", "comp", asm_text("comp", False))
        else:
            add("vert", "vert", asm_text("vert", False))
            if perform_writes_in_vertex(descriptor_type):
                add("vert_writes", "vert", asm_text("vert", True))
            add("frag", "frag", asm_text("frag", False))
            if perform_writes_in_vertex(descriptor_type):
                add("frag_writes", "frag", asm_text("frag", True))
    elif descriptor_type == STORAGE_IMAGE:
        add("comp", "comp", shader_source("comp", *args, False))
    else:
        add("vert", "vert", shader_source("vert", *args, False))
        if perform_writes_in_vertex(descriptor_type):
            add("vert_writes", "vert", shader_source("vert", *args, True))
        add("frag", "frag", shader_source("frag", *args, False))

    def flag(key, value):
        return f'{key} = {{ type = "bool", value = {"true" if value else "false"} }}'

    params = ", ".join(
        [
            f'descriptor_type = {{ type = "u32", value = {descriptor_type} }}',
            flag("update_after_bind", update_after_bind),
            flag("calculate_in_loop", calculate_in_loop),
            flag("uses_mip_maps", uses_mip_maps),
            flag("uses_runtime_array", uses_runtime_array),
            flag("lifetime_check", lifetime_check),
            flag("min_non_uniform", min_non_uniform),
        ]
    )
    derived_text = ", ".join(derived)
    return (
        f'\n[[case]]\nname = "{name}"\nrust_const = "{const}"\nrust_type = "DescriptorSetsCase"\n'
        f"programs = [ {', '.join(programs)} ]\n"
        f"params = {{ {params} }}\n"
        f"derived = {{ {derived_text} }}\n"
    )


def descriptor_type_supports_update_after_bind(t):
    return t in (STORAGE_BUFFER, STORAGE_TEXEL, UNIFORM_TEXEL, STORAGE_IMAGE, SAMPLER, SAMPLED, COMBINED)


def descriptor_type_uses_mipmaps(t):
    return t in (SAMPLER, SAMPLED, COMBINED)


CASES_MIN_NON_UNIFORM = [
    ("storage_buffer", STORAGE_BUFFER),
    ("storage_texel_buffer", STORAGE_TEXEL),
    ("uniform_texel_buffer", UNIFORM_TEXEL),
    ("uniform_buffer", UNIFORM_BUFFER),
    ("combined_image_sampler", COMBINED),
    ("storage_image", STORAGE_IMAGE),
]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--cpp", default=str(UPSTREAM_CPP))
    args = parser.parse_args()
    asm_function = load_asm_function(args.cpp)
    out = [
        "# Shader manifest for the matrix cases of dEQP-VK.descriptor_indexing\n"
        "#\n"
        "# @generated by hodow_cts/scripts/gen_descriptor_indexing_sets_manifest.py - do not hand-edit.\n\n"
        'upstream_source = "external/vulkancts/modules/vulkan/descriptor_indexing/vktDescriptorSetsIndexingTests.cpp"\n'
        'rust_module = "descriptor_indexing/sets_tests"\n'
    ]
    written = 0
    for update_after_bind in (False, True):
        for calculate_in_loop in (False, True):
            for uses_mip_maps in (False, True):
                for lifetime_check in (False, True):
                    for base, descriptor_type in CASES_AFTER_BIND_AND_LOOP:
                        if update_after_bind and not descriptor_type_supports_update_after_bind(descriptor_type):
                            continue
                        if uses_mip_maps and not descriptor_type_uses_mipmaps(descriptor_type):
                            continue
                        name = (
                            base
                            + ("_after_bind" if update_after_bind else "")
                            + ("_in_loop" if calculate_in_loop else "")
                            + ("_with_lod" if uses_mip_maps else "")
                            + ("_lifetime" if lifetime_check else "")
                        )
                        out.append(
                            toml_case(
                                name,
                                descriptor_type,
                                update_after_bind,
                                calculate_in_loop,
                                uses_mip_maps,
                                True,
                                lifetime_check,
                            )
                        )
                        written += 1
    for uses_mip_maps in (False, True):
        for base, descriptor_type in CASES_MIN_NON_UNIFORM:
            if uses_mip_maps and not descriptor_type_uses_mipmaps(descriptor_type):
                continue
            name = base + ("_with_lod" if uses_mip_maps else "") + "_minNonUniform"
            out.append(toml_case(name, descriptor_type, False, False, uses_mip_maps, True, False, asm_function))
            written += 1
    for base, descriptor_type in CASES_NO_RUNTIME_ARRAY:
        out.append(toml_case(base + "_no_runtime_array", descriptor_type, False, False, False, False, False))
        written += 1
    OUT.write_text("".join(out), encoding="utf-8")
    print(f"wrote {written} cases")


if __name__ == "__main__":
    main()
