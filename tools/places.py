"""Rebuild the Pulse globe marker table from a local Natural Earth ZIP."""
import argparse
import hashlib
from pathlib import Path
import struct
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]
SHA256 = "2963ee08f7743f13f37d5243acd77a2f7a510e26a36c7e04b920f1b381f2b251"
# Country, display label and Natural Earth ne_id. See THIRD_PARTY.md for sources.
ROWS = """
RU Москва 1159151585
DE Берлин 1159151529
EE Таллин 1159150877
CY Никосия 1159151209
AQ Южный_полюс -
JP Токио 1159151609
LT Вильнюс 1159150809
US Вашингтон 1159151573
TR Анкара 1159151255
CH Берн 1159149737
AM Ереван 1159151119
IT Рим 1159151593
PL Варшава 1159151299
TJ Душанбе 1159150609
VG Род-Таун -
CZ Прага 1159151359
FR Париж 1159151613
EG Каир 1159151603
BY Минск 1159151149
AT Вена 1159151563
VN Ханой 1159151251
AE Абу-Даби 1159150565
SE Стокгольм 1159151507
CN Пекин 1159151595
GB Лондон 1159151577
UA Киев 1159151495
IS Рейкьявик 1159150587
AL Тирана 1159151117
PT Лиссабон 1159151273
NL Амстердам 1159151519
CA Оттава 1159151059
FI Хельсинки 1159151419
ES Мадрид 1159151503
NO Осло 1159151281
DK Копенгаген 1159151437
LV Рига 1159150811
GE Тбилиси 1159150961
KZ Астана 1159150965
BE Брюссель 1159151465
RO Бухарест 1159151263
SG Сингапур 1159151627
KR Сеул 1159151523
BG София 1159151147
HU Будапешт 1159151257
BR Бразилиа 1159151443
AU Канберра 1159151161
IN Нью-Дели 1159151541
IE Дублин 1159151309
MD Кишинёв 1159150677
RS Белград 1159151079
UZ Ташкент 1159151501
AZ Баку 1159151123
SK Братислава 1159149463
GR Афины 1159151545
"""
EXCEPTIONS = {
    "AQ": ("-90", "0"),  # Geographic South Pole, arbitrary longitude
    "VG": ("18.433333", "-64.616667"),  # Wikidata Q179431 P625, revision 2582458538
}


def records(data):
    # Only the pinned dBase table below is supported.
    count, start, size = struct.unpack_from("<IHH", data, 4)
    fields = [(data[i:i+11].rstrip(b"\0").decode(), data[i+16])
              for i in range(32, start-1, 32)]
    for index in range(count):
        pos = start + size * index + 1
        row = {}
        for name, width in fields:
            row[name] = data[pos:pos+width].strip().decode()
            pos += width
        yield row


def generate(archive):
    if hashlib.sha256(archive.read_bytes()).hexdigest() != SHA256:
        raise ValueError("Expected Natural Earth Populated Places Simple 5.1.2")
    with ZipFile(archive) as z:
        data = z.read("ne_10m_populated_places_simple.dbf")
    places = {row["ne_id"]: row for row in records(data)}
    lines = []
    for line in ROWS.strip().splitlines():
        code, name, key = line.split()
        if code in EXCEPTIONS:
            lat, lon = EXCEPTIONS[code]
        else:
            row = places[key]
            if row["iso_a2"] != code:
                raise ValueError(f"Unexpected country for {key}")
            lat, lon = row["latitude"], row["longitude"]
        lines.append(f"{code} {name} {lat} {lon}\n")
    return "".join(lines).encode("utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--write", action="store_true", help="Replace the checked-in table")
    args = parser.parse_args()
    result = generate(args.archive)
    dest = ROOT / "src" / "places.txt"
    if args.write:
        dest.write_bytes(result)
    if dest.read_bytes().replace(b"\r\n", b"\n") != result:
        raise SystemExit("Marker table differs")
    print(f"Verified {len(result.splitlines())} markers")
