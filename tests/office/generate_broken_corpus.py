#!/usr/bin/env python3
"""Generate deterministic malformed, hostile and boundary OOXML packages."""

from __future__ import annotations

from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo


ROOT = Path(__file__).resolve().parent
OUT = ROOT / "broken"
REL_NS = "http://schemas.openxmlformats.org/package/2006/relationships"
OFFICE_DOC_REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument"

DOCX_MAIN = "word/document.xml"
XLSX_MAIN = "xl/workbook.xml"
PPTX_MAIN = "ppt/presentation.xml"
DOCX_TYPE = "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"
XLSX_TYPE = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"
PPTX_TYPE = "application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"


def info(name: str) -> ZipInfo:
    entry = ZipInfo(name, date_time=(2026, 1, 1, 0, 0, 0))
    entry.compress_type = ZIP_DEFLATED
    return entry


def write_zip(path: Path, entries: list[tuple[str, bytes]]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with ZipFile(path, "w", compression=ZIP_DEFLATED) as archive:
        for name, content in entries:
            archive.writestr(info(name), content)


def content_types(main_part: str | None, main_type: str | None) -> bytes:
    override = (
        f'  <Override PartName="/{main_part}" ContentType="{main_type}"/>\n'
        if main_part and main_type
        else ""
    )
    return (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
        '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">\n'
        '  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>\n'
        '  <Default Extension="xml" ContentType="application/xml"/>\n'
        f"{override}</Types>"
    ).encode("utf-8")


def root_rels(target: str) -> bytes:
    return (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
        f'<Relationships xmlns="{REL_NS}">'
        f'<Relationship Id="rId1" Type="{OFFICE_DOC_REL}" Target="{target}"/>'
        "</Relationships>"
    ).encode("utf-8")


def docx_main_xml() -> bytes:
    return (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">'
        "<w:body><w:p><w:r><w:t>synthetic</w:t></w:r></w:p></w:body></w:document>"
    ).encode("utf-8")


def xlsx_main_xml() -> bytes:
    return (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheets/></workbook>'
    ).encode("utf-8")


def pptx_main_xml() -> bytes:
    return (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<p:presentation xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"><p:sldIdLst/></p:presentation>'
    ).encode("utf-8")


def package(main_part: str, main_type: str, main_xml: bytes) -> list[tuple[str, bytes]]:
    return [
        ("[Content_Types].xml", content_types(main_part, main_type)),
        ("_rels/.rels", root_rels(main_part)),
        (main_part, main_xml),
    ]


def generate() -> None:
    OUT.mkdir(parents=True, exist_ok=True)

    (OUT / "01_not_zip.bin").write_bytes(b"not a zip archive")
    (OUT / "02_empty.bin").write_bytes(b"")
    write_zip(OUT / "03_zero_entry.zip", [])
    write_zip(OUT / "04_path_traversal.zip", [("../evil.xml", b"<a/>")])
    write_zip(OUT / "05_absolute_path.zip", [("/absolute.xml", b"<a/>")])
    write_zip(OUT / "06_backslash_path.zip", [("..\\evil.xml", b"<a/>")])

    write_zip(
        OUT / "07_too_many_entries.zip",
        [(f"entry-{index:05}", b"") for index in range(50_001)],
    )
    write_zip(
        OUT / "08_zip_bomb_ratio.zip",
        [("word/document.xml", b"A" * (16 * 1024 * 1024))],
    )

    write_zip(
        OUT / "09_missing_content_types.zip",
        [
            ("_rels/.rels", root_rels(DOCX_MAIN)),
            (DOCX_MAIN, docx_main_xml()),
        ],
    )
    write_zip(
        OUT / "10_missing_root_rels.zip",
        [
            ("[Content_Types].xml", content_types(DOCX_MAIN, DOCX_TYPE)),
            (DOCX_MAIN, docx_main_xml()),
        ],
    )
    write_zip(
        OUT / "11_missing_docx_main.zip",
        [
            ("[Content_Types].xml", content_types(DOCX_MAIN, DOCX_TYPE)),
            ("_rels/.rels", root_rels(DOCX_MAIN)),
        ],
    )
    write_zip(
        OUT / "12_missing_xlsx_main.zip",
        [
            ("[Content_Types].xml", content_types(XLSX_MAIN, XLSX_TYPE)),
            ("_rels/.rels", root_rels(XLSX_MAIN)),
        ],
    )
    write_zip(
        OUT / "13_missing_pptx_main.zip",
        [
            ("[Content_Types].xml", content_types(PPTX_MAIN, PPTX_TYPE)),
            ("_rels/.rels", root_rels(PPTX_MAIN)),
        ],
    )

    malformed = b"<w:document><w:body></w:document>"
    write_zip(
        OUT / "14_malformed_docx_xml.zip",
        package(DOCX_MAIN, DOCX_TYPE, malformed),
    )
    write_zip(
        OUT / "15_malformed_xlsx_xml.zip",
        package(XLSX_MAIN, XLSX_TYPE, b"<workbook><sheets></workbook>"),
    )
    write_zip(
        OUT / "16_malformed_pptx_xml.zip",
        package(PPTX_MAIN, PPTX_TYPE, b"<p:presentation><p:sldIdLst></p:presentation>"),
    )

    write_zip(
        OUT / "17_missing_rel_target.zip",
        [
            ("[Content_Types].xml", content_types(DOCX_MAIN, DOCX_TYPE)),
            ("_rels/.rels", root_rels("word/missing.xml")),
            (DOCX_MAIN, docx_main_xml()),
        ],
    )
    write_zip(
        OUT / "18_malformed_rels.zip",
        [
            ("[Content_Types].xml", content_types(DOCX_MAIN, DOCX_TYPE)),
            ("_rels/.rels", b"<Relationships><Relationship></Relationships>"),
            (DOCX_MAIN, docx_main_xml()),
        ],
    )
    write_zip(
        OUT / "19_content_type_missing_main.zip",
        [
            (
                "[Content_Types].xml",
                (
                    '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
                    '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
                    '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
                    "</Types>"
                ).encode("utf-8"),
            ),
            ("_rels/.rels", root_rels(DOCX_MAIN)),
            (DOCX_MAIN, docx_main_xml()),
        ],
    )
    write_zip(
        OUT / "20_unknown_format.zip",
        [
            ("[Content_Types].xml", content_types("foo.xml", "application/xml")),
            ("_rels/.rels", root_rels("foo.xml")),
            ("foo.xml", b"<foo/>"),
        ],
    )


if __name__ == "__main__":
    generate()
