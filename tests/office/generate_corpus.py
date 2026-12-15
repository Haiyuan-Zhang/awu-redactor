#!/usr/bin/env python3
"""Generate deterministic, synthetic OOXML corpus files for offline regression tests."""

from __future__ import annotations

from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
from xml.sax.saxutils import escape


TOKEN = "SECRETDATA"
ROOT = Path(__file__).resolve().parent

REL_NS = "http://schemas.openxmlformats.org/package/2006/relationships"
CORE_REL = "http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties"
OFFICE_DOC_REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument"

DOCX_MAIN_TYPE = "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"
XLSX_MAIN_TYPE = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"
PPTX_MAIN_TYPE = "application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"
CORE_TYPE = "application/vnd.openxmlformats-package.core-properties+xml"


def content_types(overrides: dict[str, str]) -> str:
    rows = "\n".join(
        f'  <Override PartName="/{name}" ContentType="{content_type}"/>'
        for name, content_type in overrides.items()
    )
    return (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
        '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">\n'
        '  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>\n'
        '  <Default Extension="xml" ContentType="application/xml"/>\n'
        f"{rows}\n"
        "</Types>"
    )


def relationships(rows: list[tuple[str, str, str]]) -> str:
    body = "\n".join(
        f'  <Relationship Id="{rel_id}" Type="{rel_type}" Target="{target}"/>'
        for rel_id, rel_type, target in rows
    )
    return (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
        f'<Relationships xmlns="{REL_NS}">\n{body}\n</Relationships>'
    )


def root_rels(main_part: str, with_core: bool = False) -> str:
    rows = [("rId1", OFFICE_DOC_REL, main_part)]
    if with_core:
        rows.append(("rId2", CORE_REL, "docProps/core.xml"))
    return relationships(rows)


def core_properties(creator: str, title: str) -> str:
    return (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
        '<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" '
        'xmlns:dc="http://purl.org/dc/elements/1.1/">'
        f"<dc:creator>{escape(creator)}</dc:creator>"
        f"<dc:title>{escape(title)}</dc:title>"
        "</cp:coreProperties>"
    )


def write_package(path: Path, entries: dict[str, str]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with ZipFile(path, "w", compression=ZIP_DEFLATED) as archive:
        for name, content in entries.items():
            info = ZipInfo(name, date_time=(2026, 1, 1, 0, 0, 0))
            info.compress_type = ZIP_DEFLATED
            archive.writestr(info, content.encode("utf-8"))


def docx_document(body: str) -> str:
    return (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
        '<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" '
        'xmlns:w14="http://schemas.microsoft.com/office/word/2010/wordml">'
        f"<w:body>{body}</w:body></w:document>"
    )


def docx_part(root: str, body: str) -> str:
    return (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
        f'<w:{root} xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">{body}</w:{root}>'
    )


def generate_docx() -> None:
    out = ROOT / "docx"
    common_types = {
        "word/document.xml": DOCX_MAIN_TYPE,
        "docProps/core.xml": CORE_TYPE,
    }

    write_package(
        out / "01_cross_run.docx",
        {
            "[Content_Types].xml": content_types(common_types),
            "_rels/.rels": root_rels("word/document.xml", True),
            "word/document.xml": docx_document(
                '<w:p w14:paraId="10000001"><w:r><w:t>SECRE</w:t></w:r><w:r><w:t>TDATA</w:t></w:r></w:p>'
                "<w:p><w:r><w:t>公开文本</w:t></w:r></w:p>"
            ),
            "docProps/core.xml": core_properties(f"{TOKEN} author", f"{TOKEN} title"),
        },
    )

    types = dict(common_types)
    types.update(
        {
            "word/header1.xml": "application/vnd.openxmlformats-officedocument.wordprocessingml.header+xml",
            "word/footer1.xml": "application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml",
            "word/comments.xml": "application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml",
        }
    )
    write_package(
        out / "02_table_header_comment.docx",
        {
            "[Content_Types].xml": content_types(types),
            "_rels/.rels": root_rels("word/document.xml", True),
            "word/_rels/document.xml.rels": relationships(
                [
                    ("rId1", "http://schemas.openxmlformats.org/officeDocument/2006/relationships/header", "header1.xml"),
                    ("rId2", "http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer", "footer1.xml"),
                    ("rId3", "http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments", "comments.xml"),
                ]
            ),
            "word/document.xml": docx_document(
                "<w:p><w:r><w:t>SECRETDATA body</w:t></w:r></w:p>"
                "<w:tbl><w:tr><w:tc><w:p><w:r><w:t>SECRETDATA cell</w:t></w:r></w:p></w:tc>"
                "<w:tc><w:p><w:r><w:t>safe cell</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"
            ),
            "word/header1.xml": docx_part(
                "hdr", "<w:p><w:r><w:t>SECRETDATA header</w:t></w:r></w:p>"
            ),
            "word/footer1.xml": docx_part(
                "ftr", "<w:p><w:r><w:t>SECRETDATA footer</w:t></w:r></w:p>"
            ),
            "word/comments.xml": docx_part(
                "comments",
                '<w:comment w:id="1"><w:p><w:r><w:t>SECRETDATA comment</w:t></w:r></w:p></w:comment>',
            ),
            "docProps/core.xml": core_properties(f"{TOKEN} author", f"{TOKEN} title"),
        },
    )

    write_package(
        out / "03_revisions.docx",
        {
            "[Content_Types].xml": content_types(common_types),
            "_rels/.rels": root_rels("word/document.xml", True),
            "word/document.xml": docx_document(
                '<w:p><w:ins w:id="1" w:author="SECRETDATA" w:date="2026-01-01T00:00:00Z">'
                "<w:r><w:t>SECRETDATA inserted</w:t></w:r></w:ins>"
                '<w:del w:id="2" w:author="SECRETDATA" w:date="2026-01-01T00:00:00Z">'
                "<w:r><w:delText>SECRETDATA deleted</w:delText></w:r></w:del></w:p>"
            ),
            "docProps/core.xml": core_properties(f"{TOKEN} author", f"{TOKEN} title"),
        },
    )

    types = dict(common_types)
    types["word/numbering.xml"] = "application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml"
    write_package(
        out / "04_numbering.docx",
        {
            "[Content_Types].xml": content_types(types),
            "_rels/.rels": root_rels("word/document.xml", True),
            "word/_rels/document.xml.rels": relationships(
                [
                    (
                        "rId1",
                        "http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering",
                        "numbering.xml",
                    )
                ]
            ),
            "word/document.xml": docx_document(
                "<w:p><w:r><w:t>SECRETDATA numbering</w:t></w:r></w:p>"
            ),
            "word/numbering.xml": docx_part("numbering", ""),
            "docProps/core.xml": core_properties(f"{TOKEN} author", f"{TOKEN} title"),
        },
    )

    write_package(
        out / "05_textbox_incomplete.docx",
        {
            "[Content_Types].xml": content_types(common_types),
            "_rels/.rels": root_rels("word/document.xml", True),
            "word/document.xml": docx_document(
                "<w:p><w:r><w:txbxContent><w:p><w:r><w:t>SECRETDATA textbox</w:t></w:r></w:p></w:txbxContent></w:r></w:p>"
            ),
            "docProps/core.xml": core_properties(f"{TOKEN} author", f"{TOKEN} title"),
        },
    )


def workbook(sheets: list[tuple[str, str, str]]) -> str:
    rows = "".join(
        f'<sheet name="{escape(name)}" sheetId="{index}" state="{state}" r:id="rId{index}"/>'
        if state
        else f'<sheet name="{escape(name)}" sheetId="{index}" r:id="rId{index}"/>'
        for index, (name, state, _part) in enumerate(sheets, 1)
    )
    return (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
        '<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" '
        'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">'
        f"<sheets>{rows}</sheets></workbook>"
    )


def worksheet(cells: str) -> str:
    return (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
        '<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">'
        f"<sheetData><row r=\"1\">{cells}</row></sheetData></worksheet>"
    )


def generate_xlsx() -> None:
    out = ROOT / "xlsx"
    base_types = {
        "xl/workbook.xml": XLSX_MAIN_TYPE,
        "xl/worksheets/sheet1.xml": "application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml",
        "xl/worksheets/sheet2.xml": "application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml",
        "xl/sharedStrings.xml": "application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml",
        "xl/comments1.xml": "application/vnd.openxmlformats-officedocument.spreadsheetml.comments+xml",
        "docProps/core.xml": CORE_TYPE,
    }
    workbook_rels = relationships(
        [
            ("rId1", "http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet", "worksheets/sheet1.xml"),
            ("rId2", "http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet", "worksheets/sheet2.xml"),
            ("rId3", "http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings", "sharedStrings.xml"),
        ]
    )
    sheet1_rels = relationships(
        [
            (
                "rId1",
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments",
                "../comments1.xml",
            )
        ]
    )

    write_package(
        out / "01_shared_inline_comments.xlsx",
        {
            "[Content_Types].xml": content_types(base_types),
            "_rels/.rels": root_rels("xl/workbook.xml", True),
            "xl/_rels/workbook.xml.rels": workbook_rels,
            "xl/workbook.xml": workbook(
                [("Sheet1", "", "xl/worksheets/sheet1.xml"), ("Hidden", "hidden", "xl/worksheets/sheet2.xml")]
            ),
            "xl/worksheets/sheet1.xml": worksheet(
                '<c r="A1" t="s"><v>0</v></c>'
                '<c r="B1" t="s"><v>0</v></c>'
                '<c r="C1" t="inlineStr"><is><t>SECRETDATA inline</t></is></c>'
            ),
            "xl/worksheets/_rels/sheet1.xml.rels": sheet1_rels,
            "xl/worksheets/sheet2.xml": worksheet(
                '<c r="A1" t="inlineStr"><is><t>SECRETDATA hidden</t></is></c>'
            ),
            "xl/sharedStrings.xml": (
                '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
                '<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="2" uniqueCount="1">'
                "<si><t>SECRETDATA shared</t></si></sst>"
            ),
            "xl/comments1.xml": (
                '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
                '<comments xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">'
                f"<authors><author>{TOKEN} author</author></authors>"
                '<commentList><comment ref="A1" authorId="0"><text><t>SECRETDATA comment</t></text></comment></commentList>'
                "</comments>"
            ),
            "docProps/core.xml": core_properties(f"{TOKEN} metadata", f"{TOKEN} title"),
        },
    )

    write_package(
        out / "02_formula_incomplete.xlsx",
        {
            "[Content_Types].xml": content_types(
                {
                    "xl/workbook.xml": XLSX_MAIN_TYPE,
                    "xl/worksheets/sheet1.xml": "application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml",
                    "docProps/core.xml": CORE_TYPE,
                }
            ),
            "_rels/.rels": root_rels("xl/workbook.xml", True),
            "xl/_rels/workbook.xml.rels": relationships(
                [
                    ("rId1", "http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet", "worksheets/sheet1.xml")
                ]
            ),
            "xl/workbook.xml": workbook([("Sheet1", "", "xl/worksheets/sheet1.xml")]),
            "xl/worksheets/sheet1.xml": worksheet(
                '<c r="A1"><f>CONCATENATE("SECRETDATA")</f><v>SECRETDATA</v></c>'
            ),
            "docProps/core.xml": core_properties(f"{TOKEN} metadata", f"{TOKEN} title"),
        },
    )

    write_package(
        out / "03_chart_drawing_incomplete.xlsx",
        {
            "[Content_Types].xml": content_types(
                {
                    "xl/workbook.xml": XLSX_MAIN_TYPE,
                    "xl/worksheets/sheet1.xml": "application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml",
                    "xl/charts/chart1.xml": "application/vnd.openxmlformats-officedocument.drawingml.chart+xml",
                    "xl/drawings/drawing1.xml": "application/vnd.openxmlformats-officedocument.drawing+xml",
                    "docProps/core.xml": CORE_TYPE,
                }
            ),
            "_rels/.rels": root_rels("xl/workbook.xml", True),
            "xl/_rels/workbook.xml.rels": relationships(
                [
                    ("rId1", "http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet", "worksheets/sheet1.xml")
                ]
            ),
            "xl/workbook.xml": workbook([("Sheet1", "", "xl/worksheets/sheet1.xml")]),
            "xl/worksheets/sheet1.xml": worksheet(
                '<c r="A1" t="inlineStr"><is><t>visible SECRETDATA</t></is></c>'
            ),
            "xl/charts/chart1.xml": (
                '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
                '<chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" '
                'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">'
                "<c:chart><c:title><c:tx><c:rich><a:p><a:r><a:t>SECRETDATA chart</a:t></a:r></a:p></c:rich></c:tx></c:title></c:chart>"
                "</chartSpace>"
            ),
            "xl/drawings/drawing1.xml": (
                '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
                '<wsDr xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing" '
                'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">'
                "<xdr:twoCellAnchor><xdr:sp><xdr:txBody><a:p><a:r><a:t>SECRETDATA drawing</a:t></a:r></a:p></xdr:txBody></xdr:sp></xdr:twoCellAnchor>"
                "</wsDr>"
            ),
            "docProps/core.xml": core_properties(f"{TOKEN} metadata", f"{TOKEN} title"),
        },
    )


def slide(body: str) -> str:
    return (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
        '<p:sld xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" '
        'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">'
        f"<p:cSld><p:spTree><p:sp><p:txBody>{body}</p:txBody></p:sp></p:spTree></p:cSld></p:sld>"
    )


def notes() -> str:
    return (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
        '<p:notes xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" '
        'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">'
        "<p:cSld><p:spTree><p:sp><p:txBody><a:p><a:r><a:t>SECRETDATA notes</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld>"
        "</p:notes>"
    )


def generate_pptx() -> None:
    out = ROOT / "pptx"
    presentation = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
        '<p:presentation xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" '
        'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">'
        '<p:sldIdLst><p:sldId id="256" r:id="rId1"/></p:sldIdLst></p:presentation>'
    )
    presentation_rels = relationships(
        [
            (
                "rId1",
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide",
                "slides/slide1.xml",
            )
        ]
    )
    base_types = {
        "ppt/presentation.xml": PPTX_MAIN_TYPE,
        "ppt/slides/slide1.xml": "application/vnd.openxmlformats-officedocument.presentationml.slide+xml",
        "ppt/notesSlides/notesSlide1.xml": "application/vnd.openxmlformats-officedocument.presentationml.notesSlide+xml",
        "docProps/core.xml": CORE_TYPE,
    }

    write_package(
        out / "01_shape_table_notes.pptx",
        {
            "[Content_Types].xml": content_types(base_types),
            "_rels/.rels": root_rels("ppt/presentation.xml", True),
            "ppt/_rels/presentation.xml.rels": presentation_rels,
            "ppt/presentation.xml": presentation,
            "ppt/slides/slide1.xml": slide(
                "<a:p><a:r><a:t>SECRE</a:t></a:r><a:r><a:t>TDATA</a:t></a:r></a:p>"
                "<a:tbl><a:tr><a:tc><a:txBody><a:p><a:r><a:t>SECRETDATA table</a:t></a:r></a:p></a:txBody></a:tc></a:tr></a:tbl>"
            ),
            "ppt/slides/_rels/slide1.xml.rels": relationships(
                [
                    (
                        "rId1",
                        "http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesSlide",
                        "../notesSlides/notesSlide1.xml",
                    )
                ]
            ),
            "ppt/notesSlides/notesSlide1.xml": notes(),
            "docProps/core.xml": core_properties(f"{TOKEN} metadata", f"{TOKEN} title"),
        },
    )

    write_package(
        out / "02_metadata.pptx",
        {
            "[Content_Types].xml": content_types(
                {
                    "ppt/presentation.xml": PPTX_MAIN_TYPE,
                    "ppt/slides/slide1.xml": "application/vnd.openxmlformats-officedocument.presentationml.slide+xml",
                    "docProps/core.xml": CORE_TYPE,
                }
            ),
            "_rels/.rels": root_rels("ppt/presentation.xml", True),
            "ppt/_rels/presentation.xml.rels": presentation_rels,
            "ppt/presentation.xml": presentation,
            "ppt/slides/slide1.xml": slide("<a:p><a:r><a:t>safe slide</a:t></a:r></a:p>"),
            "docProps/core.xml": core_properties(f"{TOKEN} metadata", f"{TOKEN} title"),
        },
    )

    write_package(
        out / "03_animation_incomplete.pptx",
        {
            "[Content_Types].xml": content_types(
                {
                    "ppt/presentation.xml": PPTX_MAIN_TYPE,
                    "ppt/slides/slide1.xml": "application/vnd.openxmlformats-officedocument.presentationml.slide+xml",
                    "docProps/core.xml": CORE_TYPE,
                }
            ),
            "_rels/.rels": root_rels("ppt/presentation.xml", True),
            "ppt/_rels/presentation.xml.rels": presentation_rels,
            "ppt/presentation.xml": presentation,
            "ppt/slides/slide1.xml": slide(
                "<a:p><a:r><a:t>SECRETDATA animation</a:t></a:r></a:p><p:timing/>"
            ),
            "docProps/core.xml": core_properties(f"{TOKEN} metadata", f"{TOKEN} title"),
        },
    )


def generate_docx_variants() -> None:
    out = ROOT / "docx"
    common_types = {
        "word/document.xml": DOCX_MAIN_TYPE,
        "docProps/core.xml": CORE_TYPE,
    }
    for index in range(6, 41):
        token = f"{TOKEN}-{index:02}"
        if index % 3 == 0:
            body = (
                f"<w:tbl><w:tr><w:tc><w:p><w:r><w:t>{token} cell</w:t></w:r></w:p></w:tc>"
                "<w:tc><w:p><w:r><w:t>safe cell</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"
            )
        elif index % 3 == 1:
            body = (
                "<w:p><w:r><w:t>SECRE</w:t></w:r>"
                f"<w:r><w:t>TDATA-{index:02}</w:t></w:r></w:p>"
            )
        else:
            body = (
                f'<w:p><w:ins w:author="{token} author">'
                f"<w:r><w:t>{token}</w:t></w:r></w:ins>"
                "<w:r><w:t>safe tail</w:t></w:r></w:p>"
            )
        write_package(
            out / f"{index:02}_docx_variant.docx",
            {
                "[Content_Types].xml": content_types(common_types),
                "_rels/.rels": root_rels("word/document.xml", True),
                "word/document.xml": docx_document(body),
                "docProps/core.xml": core_properties(
                    f"{token} author", f"{token} title"
                ),
            },
        )


def generate_xlsx_variants() -> None:
    out = ROOT / "xlsx"
    for index in range(4, 31):
        token = f"{TOKEN}-{index:02}"
        shared = index % 2 == 1
        with_comments = index % 5 == 0
        types = {
            "xl/workbook.xml": XLSX_MAIN_TYPE,
            "xl/worksheets/sheet1.xml": "application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml",
            "docProps/core.xml": CORE_TYPE,
        }
        if shared:
            types["xl/sharedStrings.xml"] = (
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"
            )
        if with_comments:
            types["xl/comments1.xml"] = (
                "application/vnd.openxmlformats-officedocument.spreadsheetml.comments+xml"
            )
        if shared:
            cell = '<c r="A1" t="s"><v>0</v></c>'
            shared_xml = (
                '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
                '<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="1" uniqueCount="1">'
                f"<si><t>{token}</t></si></sst>"
            )
        else:
            cell = f'<c r="A1" t="inlineStr"><is><t>{token}</t></is></c>'
            shared_xml = None
        entries = {
            "[Content_Types].xml": content_types(types),
            "_rels/.rels": root_rels("xl/workbook.xml", True),
            "xl/_rels/workbook.xml.rels": relationships(
                [
                    (
                        "rId1",
                        "http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet",
                        "worksheets/sheet1.xml",
                    )
                ]
            ),
            "xl/workbook.xml": workbook([("Sheet1", "", "xl/worksheets/sheet1.xml")]),
            "xl/worksheets/sheet1.xml": worksheet(cell),
            "docProps/core.xml": core_properties(f"{token} metadata", f"{token} title"),
        }
        if shared_xml is not None:
            entries["xl/sharedStrings.xml"] = shared_xml
        if with_comments:
            entries["xl/worksheets/_rels/sheet1.xml.rels"] = relationships(
                [
                    (
                        "rId1",
                        "http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments",
                        "../comments1.xml",
                    )
                ]
            )
            entries["xl/comments1.xml"] = (
                '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
                '<comments xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">'
                f"<authors><author>{token} author</author></authors>"
                f'<commentList><comment ref="A1" authorId="0"><text><t>{token} comment</t></text></comment></commentList>'
                "</comments>"
            )
        write_package(out / f"{index:02}_xlsx_variant.xlsx", entries)


def generate_pptx_variants() -> None:
    out = ROOT / "pptx"
    presentation = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
        '<p:presentation xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" '
        'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">'
        '<p:sldIdLst><p:sldId id="256" r:id="rId1"/></p:sldIdLst></p:presentation>'
    )
    presentation_rels = relationships(
        [
            (
                "rId1",
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide",
                "slides/slide1.xml",
            )
        ]
    )
    for index in range(4, 31):
        token = f"{TOKEN}-{index:02}"
        with_notes = index % 4 == 0
        body = (
            "<a:p><a:r><a:t>SECRE</a:t></a:r>"
            f"<a:r><a:t>TDATA-{index:02}</a:t></a:r></a:p>"
        )
        if index % 3 == 0:
            body += (
                "<a:tbl><a:tr><a:tc><a:txBody><a:p><a:r>"
                f"<a:t>{token} table</a:t>"
                "</a:r></a:p></a:txBody></a:tc></a:tr></a:tbl>"
            )
        types = {
            "ppt/presentation.xml": PPTX_MAIN_TYPE,
            "ppt/slides/slide1.xml": "application/vnd.openxmlformats-officedocument.presentationml.slide+xml",
            "docProps/core.xml": CORE_TYPE,
        }
        if with_notes:
            types["ppt/notesSlides/notesSlide1.xml"] = (
                "application/vnd.openxmlformats-officedocument.presentationml.notesSlide+xml"
            )
        entries = {
            "[Content_Types].xml": content_types(types),
            "_rels/.rels": root_rels("ppt/presentation.xml", True),
            "ppt/_rels/presentation.xml.rels": presentation_rels,
            "ppt/presentation.xml": presentation,
            "ppt/slides/slide1.xml": slide(body),
            "docProps/core.xml": core_properties(f"{token} metadata", f"{token} title"),
        }
        if with_notes:
            entries["ppt/slides/_rels/slide1.xml.rels"] = relationships(
                [
                    (
                        "rId1",
                        "http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesSlide",
                        "../notesSlides/notesSlide1.xml",
                    )
                ]
            )
            entries["ppt/notesSlides/notesSlide1.xml"] = notes()
        write_package(out / f"{index:02}_pptx_variant.pptx", entries)


def main() -> None:
    generate_docx()
    generate_xlsx()
    generate_pptx()
    generate_docx_variants()
    generate_xlsx_variants()
    generate_pptx_variants()


if __name__ == "__main__":
    main()
