#!/usr/bin/env python3
"""
CET-4 / CET-6 idempotent PostgreSQL data importer.

Reads structured exam JSON files and local .m4a audio files from DATA_DIR
(default: ./data) and populates PostgreSQL tables defined in 001_init.sql:
  - audio_assets
  - question_groups
  - questions
  - papers
  - paper_items

Usage:
  python scripts/import_data.py --data-dir ./data --dry-run
  python scripts/import_data.py --data-dir ./data --database-url postgresql://user:pass@localhost:5432/cet
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import struct
import sys
from dataclasses import dataclass
from decimal import Decimal
from pathlib import Path
from typing import Any


def parse_m4a_duration_sec(file_path: Path) -> float | None:
    """Parse duration in seconds from an MP4/M4A file's moov -> mvhd atom (pure Python)."""
    try:
        file_size = file_path.stat().st_size
        with file_path.open("rb") as f:
            pos = 0
            while pos + 8 <= file_size:
                f.seek(pos)
                header = f.read(8)
                if len(header) < 8:
                    break
                size, box_type = struct.unpack(">I4s", header)
                header_len = 8
                if size == 1:
                    ext = f.read(8)
                    if len(ext) < 8:
                        break
                    size = struct.unpack(">Q", ext)[0]
                    header_len = 16
                elif size == 0:
                    size = file_size - pos
                if size < header_len:
                    break

                if box_type == b"moov":
                    moov_end = pos + size
                    child_pos = pos + header_len
                    while child_pos + 8 <= moov_end:
                        f.seek(child_pos)
                        cheader = f.read(8)
                        if len(cheader) < 8:
                            break
                        csize, ctype = struct.unpack(">I4s", cheader)
                        cheader_len = 8
                        if csize == 1:
                            cext = f.read(8)
                            if len(cext) < 8:
                                break
                            csize = struct.unpack(">Q", cext)[0]
                            cheader_len = 16
                        elif csize == 0:
                            csize = moov_end - child_pos
                        if csize < cheader_len:
                            break

                        if ctype == b"mvhd":
                            f.seek(child_pos + cheader_len)
                            ver_flags = f.read(4)
                            if len(ver_flags) < 4:
                                return None
                            version = ver_flags[0]
                            if version == 0:
                                data = f.read(16)
                                if len(data) < 16:
                                    return None
                                _ct, _mt, timescale, duration = struct.unpack(">IIII", data)
                            elif version == 1:
                                data = f.read(28)
                                if len(data) < 28:
                                    return None
                                _ct, _mt, timescale, duration = struct.unpack(">QQIQ", data)
                            else:
                                return None
                            if timescale > 0:
                                return round(duration / timescale, 2)
                            return None
                        child_pos += csize
                    return None
                pos += size
    except OSError:
        return None
    return None


def canonical_json(obj: Any) -> str:
    return json.dumps(obj, ensure_ascii=False, sort_keys=True, separators=(",", ":"))


def sha256_hex(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def load_dotenv_database_url(repo_root: Path) -> str | None:
    for candidate in [repo_root / ".env", repo_root / "backend" / ".env"]:
        if not candidate.exists():
            continue
        for raw_line in candidate.read_text(encoding="utf-8").splitlines():
            line = raw_line.strip()
            if not line or line.startswith("#") or "=" not in line:
                continue
            key, val = line.split("=", 1)
            if key.strip() == "DATABASE_URL":
                return val.strip().strip('"').strip("'")
    return None


@dataclass
class PreparedQuestion:
    order_in_group: int
    default_no: int | None
    question_type: str
    stem: str
    options: list[dict[str, str]] | None
    correct_answer: str | None
    audio_start_sec: float | None
    audio_end_sec: float | None
    weight: Decimal


@dataclass
class PreparedGroup:
    exam_type: str
    group_type: str
    sub_category: str | None
    content_hash: str
    directions: str | None
    intro: str | None
    title: str | None
    content: dict[str, Any]
    audio_storage_path: str | None
    audio_source_key: str | None
    audio_start_sec: float | None
    audio_end_sec: float | None
    source_year: int
    source_month: int
    section_key: str
    sort_order: int
    start_no: int | None
    questions: list[PreparedQuestion]


def build_paper_groups(paper: dict[str, Any]) -> list[PreparedGroup]:
    exam_type: str = paper["exam_type"]
    year: int = paper["year"]
    month: int = paper["month"]
    sections: dict[str, Any] = paper["sections"]

    groups: list[PreparedGroup] = []
    sort_order = 1

    # 1. Writing
    writing = sections["writing"]
    w_dir = writing["directions"]
    w_hash = sha256_hex(f"{exam_type}|writing|{w_dir}")
    groups.append(
        PreparedGroup(
            exam_type=exam_type,
            group_type="writing",
            sub_category=None,
            content_hash=w_hash,
            directions=w_dir,
            intro=None,
            title=f"{year}年{month}月 {exam_type.upper()} 写作",
            content={"prompt": w_dir},
            audio_storage_path=None,
            audio_source_key=None,
            audio_start_sec=None,
            audio_end_sec=None,
            source_year=year,
            source_month=month,
            section_key="writing",
            sort_order=sort_order,
            start_no=None,
            questions=[
                PreparedQuestion(
                    order_in_group=1,
                    default_no=None,
                    question_type="subjective",
                    stem=w_dir,
                    options=None,
                    correct_answer=None,
                    audio_start_sec=None,
                    audio_end_sec=None,
                    weight=Decimal("106.50"),
                )
            ],
        )
    )
    sort_order += 1

    # 2. Listening (Section A / B / C)
    listening = sections["listening"]
    for sec_name, sec_key, q_weight in [
        ("section_a", "listening_a", Decimal("7.10")),
        ("section_b", "listening_b", Decimal("7.10")),
        ("section_c", "listening_c", Decimal("14.20")),
    ]:
        for item in listening.get(sec_name, []):
            audio = item.get("audio")
            storage_path = audio["file_path"] if audio else None
            source_key = None
            group_start = None
            group_end = None
            q_range_map: dict[int, tuple[float, float]] = {}
            audio_timing = None

            if audio:
                stem_key = Path(storage_path).stem
                source_key = f"{exam_type}_{stem_key}"
                p_range = audio.get("passage_range")
                qs_range = audio.get("questions_range")
                if p_range:
                    group_start = float(p_range["start"])
                    group_end = float(p_range["end"])
                if qs_range:
                    if group_start is None:
                        group_start = float(qs_range["start"])
                    group_end = max(group_end or 0.0, float(qs_range["end"]))
                for qr in audio.get("question_ranges", []):
                    q_range_map[int(qr["number"])] = (float(qr["start"]), float(qr["end"]))
                audio_timing = {
                    "passage_range": p_range,
                    "questions_range": qs_range,
                    "paragraph_ranges": audio.get("paragraph_ranges", []),
                }

            l_hash = sha256_hex(
                f"{exam_type}|listening|"
                + canonical_json({"transcript": item["transcript"], "questions": item["questions"]})
            )
            q_list: list[PreparedQuestion] = []
            for idx, q in enumerate(item["questions"], start=1):
                q_no = int(q["number"])
                qr_pair = q_range_map.get(q_no)
                q_list.append(
                    PreparedQuestion(
                        order_in_group=idx,
                        default_no=q_no,
                        question_type="single_choice",
                        stem=q["question"],
                        options=q["options"],
                        correct_answer=q.get("answer"),
                        audio_start_sec=qr_pair[0] if qr_pair else None,
                        audio_end_sec=qr_pair[1] if qr_pair else None,
                        weight=q_weight,
                    )
                )

            start_no = q_list[0].default_no if q_list else None
            cat = item.get("category")
            groups.append(
                PreparedGroup(
                    exam_type=exam_type,
                    group_type="listening",
                    sub_category=cat,
                    content_hash=l_hash,
                    directions=item.get("directions"),
                    intro=item.get("intro"),
                    title=item.get("intro") or f"{cat or '听力'} ({sec_key})",
                    content={
                        "transcript": item["transcript"],
                        "audio_timing": audio_timing,
                    },
                    audio_storage_path=storage_path,
                    audio_source_key=source_key,
                    audio_start_sec=group_start,
                    audio_end_sec=group_end,
                    source_year=year,
                    source_month=month,
                    section_key=sec_key,
                    sort_order=sort_order,
                    start_no=start_no,
                    questions=q_list,
                )
            )
            sort_order += 1

    # 3. Reading Section A: Banked Cloze
    reading = sections["reading"]
    bc = reading.get("banked_cloze")
    if bc:
        bc_hash = sha256_hex(f"{exam_type}|banked_cloze|{canonical_json(bc)}")
        answers_map: dict[str, dict[str, str]] = bc.get("answers", {})
        sorted_nos = sorted((int(k) for k in answers_map.keys()))
        bc_questions = [
            PreparedQuestion(
                order_in_group=idx,
                default_no=q_no,
                question_type="word_bank",
                stem=f"Blank {q_no}",
                options=None,
                correct_answer=answers_map[str(q_no)]["label"],
                audio_start_sec=None,
                audio_end_sec=None,
                weight=Decimal("3.55"),
            )
            for idx, q_no in enumerate(sorted_nos, start=1)
        ]
        first_para = bc["paragraphs"][0]["full_text"] if bc.get("paragraphs") else ""
        bc_title = (first_para[:80].rstrip() + "...") if len(first_para) > 80 else first_para
        groups.append(
            PreparedGroup(
                exam_type=exam_type,
                group_type="banked_cloze",
                sub_category=None,
                content_hash=bc_hash,
                directions=bc.get("directions"),
                intro=None,
                title=bc_title or f"{year}年{month}月 选词填空",
                content={
                    "paragraphs": bc["paragraphs"],
                    "word_bank": bc["word_bank"],
                },
                audio_storage_path=None,
                audio_source_key=None,
                audio_start_sec=None,
                audio_end_sec=None,
                source_year=year,
                source_month=month,
                section_key="reading_a",
                sort_order=sort_order,
                start_no=sorted_nos[0] if sorted_nos else None,
                questions=bc_questions,
            )
        )
        sort_order += 1

    # 4. Reading Section B: Long Reading
    lr = reading.get("long_reading")
    if lr:
        lr_hash = sha256_hex(f"{exam_type}|long_reading|{canonical_json(lr)}")
        lr_questions = [
            PreparedQuestion(
                order_in_group=idx,
                default_no=int(stmt["number"]),
                question_type="paragraph_match",
                stem=stmt["statement"],
                options=None,
                correct_answer=stmt.get("answer"),
                audio_start_sec=None,
                audio_end_sec=None,
                weight=Decimal("7.10"),
            )
            for idx, stmt in enumerate(lr.get("statements", []), start=1)
        ]
        groups.append(
            PreparedGroup(
                exam_type=exam_type,
                group_type="long_reading",
                sub_category=None,
                content_hash=lr_hash,
                directions=lr.get("directions"),
                intro=None,
                title=lr.get("title") or f"{year}年{month}月 长篇阅读",
                content={"paragraphs": lr["paragraphs"]},
                audio_storage_path=None,
                audio_source_key=None,
                audio_start_sec=None,
                audio_end_sec=None,
                source_year=year,
                source_month=month,
                section_key="reading_b",
                sort_order=sort_order,
                start_no=lr_questions[0].default_no if lr_questions else None,
                questions=lr_questions,
            )
        )
        sort_order += 1

    # 5. Reading Section C: Careful Reading
    for cr in reading.get("careful_reading", []):
        cr_hash = sha256_hex(
            f"{exam_type}|careful_reading|"
            + canonical_json({"paragraphs": cr["paragraphs"], "questions": cr["questions"]})
        )
        cr_questions = [
            PreparedQuestion(
                order_in_group=idx,
                default_no=int(q["number"]),
                question_type="single_choice",
                stem=q["question"],
                options=q["options"],
                correct_answer=q.get("answer"),
                audio_start_sec=None,
                audio_end_sec=None,
                weight=Decimal("14.20"),
            )
            for idx, q in enumerate(cr.get("questions", []), start=1)
        ]
        first_p = cr["paragraphs"][0] if cr.get("paragraphs") else ""
        cr_title = (first_p[:80].rstrip() + "...") if len(first_p) > 80 else first_p
        groups.append(
            PreparedGroup(
                exam_type=exam_type,
                group_type="careful_reading",
                sub_category=cr.get("passage_label"),
                content_hash=cr_hash,
                directions=cr.get("directions"),
                intro=cr.get("intro"),
                title=cr_title or cr.get("passage_label") or f"{year}年{month}月 仔细阅读",
                content={
                    "passage_label": cr.get("passage_label"),
                    "paragraphs": cr["paragraphs"],
                },
                audio_storage_path=None,
                audio_source_key=None,
                audio_start_sec=None,
                audio_end_sec=None,
                source_year=year,
                source_month=month,
                section_key="reading_c",
                sort_order=sort_order,
                start_no=cr_questions[0].default_no if cr_questions else None,
                questions=cr_questions,
            )
        )
        sort_order += 1

    # 6. Translation
    trans = sections["translation"]
    t_passage = trans["passage"]
    t_hash = sha256_hex(f"{exam_type}|translation|{t_passage}")
    t_title = (t_passage[:40].rstrip() + "...") if len(t_passage) > 40 else t_passage
    groups.append(
        PreparedGroup(
            exam_type=exam_type,
            group_type="translation",
            sub_category=None,
            content_hash=t_hash,
            directions=trans.get("directions"),
            intro=None,
            title=t_title,
            content={"passage": t_passage},
            audio_storage_path=None,
            audio_source_key=None,
            audio_start_sec=None,
            audio_end_sec=None,
            source_year=year,
            source_month=month,
            section_key="translation",
            sort_order=sort_order,
            start_no=None,
            questions=[
                PreparedQuestion(
                    order_in_group=1,
                    default_no=None,
                    question_type="subjective",
                    stem=t_passage,
                    options=None,
                    correct_answer=None,
                    audio_start_sec=None,
                    audio_end_sec=None,
                    weight=Decimal("106.50"),
                )
            ],
        )
    )

    return groups


def sha256_file(file_path: Path) -> str:
    h = hashlib.sha256()
    with file_path.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def collect_audio_metadata(
    data_dir: Path, papers: list[dict[str, Any]]
) -> tuple[dict[str, dict[str, Any]], dict[str, str]]:
    """
    Scan referenced .m4a audio files and deduplicate byte-identical recordings by SHA-256.

    Returns:
      - assets_by_hash: content_hash -> canonical asset metadata (including alias_source_keys)
      - source_key_to_hash: original source_key (e.g. cet4_2016-06-set3) -> content_hash
    """
    assets_by_hash: dict[str, dict[str, Any]] = {}
    source_key_to_hash: dict[str, str] = {}
    max_end_by_hash: dict[str, float] = {}

    for paper in papers:
        exam_type = paper["exam_type"]
        listening = paper["sections"]["listening"]
        for sec_name in ("section_a", "section_b", "section_c"):
            for item in listening.get(sec_name, []):
                audio = item.get("audio")
                if not audio:
                    continue
                storage_path: str = audio["file_path"].replace("\\", "/")
                source_key = f"{exam_type}_{Path(storage_path).stem}"

                content_hash = source_key_to_hash.get(source_key)
                if content_hash is None:
                    abs_audio = data_dir / storage_path
                    if not abs_audio.exists():
                        raise FileNotFoundError(f"Audio file not found: {abs_audio}")
                    content_hash = sha256_file(abs_audio)
                    source_key_to_hash[source_key] = content_hash

                    if content_hash not in assets_by_hash:
                        file_size = abs_audio.stat().st_size
                        duration = parse_m4a_duration_sec(abs_audio)
                        assets_by_hash[content_hash] = {
                            "exam_type": exam_type,
                            "source_key": source_key,
                            "content_hash": content_hash,
                            "storage_path": storage_path,
                            "duration_sec": duration,
                            "file_size": file_size,
                            "alias_source_keys": [source_key],
                        }
                    else:
                        if source_key not in assets_by_hash[content_hash]["alias_source_keys"]:
                            assets_by_hash[content_hash]["alias_source_keys"].append(source_key)

                q_end = (audio.get("questions_range") or {}).get("end")
                p_end = (audio.get("passage_range") or {}).get("end")
                candidate_end = max(float(q_end or 0.0), float(p_end or 0.0))
                max_end_by_hash[content_hash] = max(
                    max_end_by_hash.get(content_hash, 0.0), candidate_end
                )

    for content_hash, meta in assets_by_hash.items():
        if meta["duration_sec"] is None:
            meta["duration_sec"] = round(max_end_by_hash.get(content_hash, 0.0) + 10.0, 2)

    return assets_by_hash, source_key_to_hash


def run_dry_run(data_dir: Path, papers: list[dict[str, Any]]) -> None:
    audio_by_hash, source_key_to_hash = collect_audio_metadata(data_dir, papers)
    unique_hashes: set[str] = set()
    total_group_refs = 0
    total_unique_questions = 0
    dedup_hits = 0

    for paper in papers:
        groups = build_paper_groups(paper)
        for g in groups:
            total_group_refs += 1
            if g.content_hash in unique_hashes:
                dedup_hits += 1
            else:
                unique_hashes.add(g.content_hash)
                total_unique_questions += len(g.questions)

    durations = [a["duration_sec"] for a in audio_by_hash.values()]
    raw_audio_count = len(source_key_to_hash)
    print("=== DRY RUN SUMMARY ===")
    print(f"Data directory        : {data_dir.resolve()}")
    print(f"Papers parsed         : {len(papers)}")
    print(
        f"Unique audio assets   : {len(audio_by_hash)} / {raw_audio_count} files "
        f"(deduplicated {raw_audio_count - len(audio_by_hash)}, "
        f"duration min={min(durations):.1f}s, max={max(durations):.1f}s)"
    )
    print(f"Paper-item links      : {total_group_refs}")
    print(f"Unique question_groups: {len(unique_hashes)} (deduplicated {dedup_hits})")
    print(f"Unique questions      : {total_unique_questions}")


def run_import(data_dir: Path, database_url: str, papers: list[dict[str, Any]]) -> None:
    try:
        import psycopg
        from psycopg.types.json import Jsonb
    except ImportError as exc:
        raise SystemExit(
            "Missing dependency 'psycopg'. Install via:\n"
            "  pip install -r scripts/requirements.txt"
        ) from exc

    audio_by_hash, source_key_to_hash = collect_audio_metadata(data_dir, papers)

    stats = {
        "audio_inserted": 0,
        "audio_dedup_merged": 0,
        "groups_inserted": 0,
        "groups_reused": 0,
        "questions_inserted": 0,
        "papers_inserted": 0,
        "papers_reused": 0,
        "paper_items_inserted": 0,
    }

    with psycopg.connect(database_url, autocommit=False) as conn:
        with conn.cursor() as cur:
            # 1. Deduplicated audio_assets upsert (by content_hash) + merge any pre-existing dup rows
            audio_id_by_hash: dict[str, int] = {}
            for content_hash, meta in audio_by_hash.items():
                alias_keys: list[str] = meta["alias_source_keys"]
                cur.execute(
                    """
                    SELECT id, source_key, content_hash
                    FROM audio_assets
                    WHERE content_hash = %s OR source_key = ANY(%s)
                    ORDER BY id ASC
                    """,
                    (content_hash, alias_keys),
                )
                existing_rows = cur.fetchall()

                if existing_rows:
                    canonical_id = existing_rows[0][0]
                    dup_ids = [r[0] for r in existing_rows[1:]]
                    if dup_ids:
                        cur.execute(
                            """
                            UPDATE question_groups
                            SET audio_asset_id = %s
                            WHERE audio_asset_id = ANY(%s)
                            """,
                            (canonical_id, dup_ids),
                        )
                        cur.execute(
                            "DELETE FROM audio_assets WHERE id = ANY(%s)",
                            (dup_ids,),
                        )
                        stats["audio_dedup_merged"] += len(dup_ids)

                    if existing_rows[0][2] != content_hash:
                        cur.execute(
                            "UPDATE audio_assets SET content_hash = %s, storage_path = %s WHERE id = %s",
                            (content_hash, meta["storage_path"], canonical_id),
                        )
                    audio_id_by_hash[content_hash] = canonical_id
                else:
                    cur.execute(
                        """
                        INSERT INTO audio_assets (
                            exam_type, source_key, content_hash, storage_path, duration_sec, file_size
                        )
                        VALUES (%s, %s, %s, %s, %s, %s)
                        RETURNING id
                        """,
                        (
                            meta["exam_type"],
                            meta["source_key"],
                            content_hash,
                            meta["storage_path"],
                            meta["duration_sec"],
                            meta["file_size"],
                        ),
                    )
                    audio_id_by_hash[content_hash] = cur.fetchone()[0]
                    stats["audio_inserted"] += 1

            conn.commit()

            # 2. Import each paper inside its own savepoint/transaction
            group_id_cache: dict[str, int] = {}
            for paper in papers:
                groups = build_paper_groups(paper)
                objective_count = sum(
                    1 for g in groups for q in g.questions if q.question_type != "subjective"
                )
                subjective_count = sum(
                    1 for g in groups for q in g.questions if q.question_type == "subjective"
                )

                cur.execute(
                    """
                    INSERT INTO papers (
                        paper_type, exam_type, title, source_uuid,
                        year, month, set_number, is_public, time_limit_sec, metadata
                    )
                    VALUES ('official', %s, %s, %s, %s, %s, %s, true, 7500, %s)
                    ON CONFLICT (source_uuid) DO NOTHING
                    RETURNING id
                    """,
                    (
                        paper["exam_type"],
                        paper["title"],
                        paper["paper_id"],
                        paper["year"],
                        paper["month"],
                        paper["set_number"],
                        Jsonb(
                            {
                                "objective_count": objective_count,
                                "subjective_count": subjective_count,
                            }
                        ),
                    ),
                )
                p_row = cur.fetchone()
                if p_row:
                    paper_id = p_row[0]
                    stats["papers_inserted"] += 1
                else:
                    cur.execute(
                        "SELECT id FROM papers WHERE source_uuid = %s",
                        (paper["paper_id"],),
                    )
                    paper_id = cur.fetchone()[0]
                    stats["papers_reused"] += 1

                for g in groups:
                    group_id = group_id_cache.get(g.content_hash)
                    if group_id is None:
                        audio_asset_id = (
                            audio_id_by_hash[source_key_to_hash[g.audio_source_key]]
                            if g.audio_source_key
                            else None
                        )
                        cur.execute(
                            """
                            INSERT INTO question_groups (
                                exam_type, group_type, sub_category, content_hash,
                                directions, intro, title, content,
                                audio_asset_id, audio_start_sec, audio_end_sec,
                                question_count, source_year, source_month
                            )
                            VALUES (%s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s)
                            ON CONFLICT (content_hash) DO NOTHING
                            RETURNING id
                            """,
                            (
                                g.exam_type,
                                g.group_type,
                                g.sub_category,
                                g.content_hash,
                                g.directions,
                                g.intro,
                                g.title,
                                Jsonb(g.content),
                                audio_asset_id,
                                g.audio_start_sec,
                                g.audio_end_sec,
                                len(g.questions),
                                g.source_year,
                                g.source_month,
                            ),
                        )
                        g_row = cur.fetchone()
                        if g_row:
                            group_id = g_row[0]
                            stats["groups_inserted"] += 1
                            for q in g.questions:
                                cur.execute(
                                    """
                                    INSERT INTO questions (
                                        group_id, order_in_group, default_no, question_type,
                                        stem, options, correct_answer,
                                        audio_start_sec, audio_end_sec, weight
                                    )
                                    VALUES (%s, %s, %s, %s, %s, %s, %s, %s, %s, %s)
                                    ON CONFLICT (group_id, order_in_group) DO NOTHING
                                    """,
                                    (
                                        group_id,
                                        q.order_in_group,
                                        q.default_no,
                                        q.question_type,
                                        q.stem,
                                        Jsonb(q.options) if q.options is not None else None,
                                        q.correct_answer,
                                        q.audio_start_sec,
                                        q.audio_end_sec,
                                        q.weight,
                                    ),
                                )
                                stats["questions_inserted"] += cur.rowcount
                        else:
                            cur.execute(
                                "SELECT id FROM question_groups WHERE content_hash = %s",
                                (g.content_hash,),
                            )
                            group_id = cur.fetchone()[0]
                            stats["groups_reused"] += 1
                        group_id_cache[g.content_hash] = group_id
                    else:
                        stats["groups_reused"] += 1

                    cur.execute(
                        """
                        INSERT INTO paper_items (paper_id, group_id, section_key, sort_order, start_no)
                        VALUES (%s, %s, %s, %s, %s)
                        ON CONFLICT (paper_id, group_id) DO NOTHING
                        """,
                        (paper_id, group_id, g.section_key, g.sort_order, g.start_no),
                    )
                    stats["paper_items_inserted"] += cur.rowcount

                conn.commit()

    print("=== IMPORT COMPLETED ===")
    for k, v in stats.items():
        print(f"{k:22s}: {v}")


def main() -> int:
    repo_root = Path(__file__).resolve().parent.parent
    parser = argparse.ArgumentParser(description="Import CET-4/6 JSON papers into PostgreSQL")
    parser.add_argument(
        "--data-dir",
        type=Path,
        default=Path(os.environ.get("DATA_DIR", str(repo_root / "data"))),
        help="Path to cet-exam-data directory (default: ./data)",
    )
    parser.add_argument(
        "--database-url",
        type=str,
        default=os.environ.get("DATABASE_URL") or load_dotenv_database_url(repo_root),
        help="PostgreSQL connection string (or DATABASE_URL env / backend/.env)",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Parse and validate JSON + audio metadata without writing to PostgreSQL",
    )
    args = parser.parse_args()

    data_dir: Path = args.data_dir
    papers: list[dict[str, Any]] = []
    for filename in ("cet4_full_papers.json", "cet6_full_papers.json"):
        p = data_dir / filename
        if not p.exists():
            print(f"Error: dataset file not found: {p}", file=sys.stderr)
            return 1
        papers.extend(json.loads(p.read_text(encoding="utf-8")))

    if args.dry_run:
        run_dry_run(data_dir, papers)
        return 0

    if not args.database_url:
        print(
            "Error: --database-url or DATABASE_URL (or backend/.env) is required unless --dry-run is set.",
            file=sys.stderr,
        )
        return 1

    run_import(data_dir, args.database_url, papers)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
