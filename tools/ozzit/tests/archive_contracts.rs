// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! ZIP records Python's zipfile reads or refuses, built byte by byte.
use ozzit::archive::{self, Parts};

type Read = Result<Vec<(String, Vec<u8>)>, String>;

fn fields(out: &mut Vec<u8>, values: &[u16]) {
    for value in values {
        out.extend(value.to_le_bytes());
    }
}
/// A local header: version 2.0, the given flags, method, CRC and (compressed, file) sizes.
fn local(name: &[u8], method: u16, flags: u16, crc: u32, sizes: (u32, u32)) -> Vec<u8> {
    let mut out = b"PK\x03\x04\x14\x00".to_vec();
    fields(&mut out, &[flags, method, 0, 0x21]);
    for value in [crc, sizes.0, sizes.1] {
        out.extend(value.to_le_bytes());
    }
    fields(&mut out, &[name.len() as u16, 0]);
    out.extend(name);
    out
}
/// The matching central record, with `extra` and the local header at `offset`.
fn central(
    name: &[u8],
    method: u16,
    flags: u16,
    crc: u32,
    sizes: (u32, u32),
    offset: u32,
    extra: &[u8],
) -> Vec<u8> {
    let mut out = b"PK\x01\x02\x14\x00\x14\x00".to_vec();
    fields(&mut out, &[flags, method, 0, 0x21]);
    for value in [crc, sizes.0, sizes.1] {
        out.extend(value.to_le_bytes());
    }
    fields(&mut out, &[name.len() as u16, extra.len() as u16, 0, 0, 0]);
    out.extend([0; 4]);
    out.extend(offset.to_le_bytes());
    out.extend(name);
    out.extend(extra);
    out
}
fn end_of(body: &[u8], directory: &[u8], count: u16) -> Vec<u8> {
    let mut out = [body, directory, b"PK\x05\x06\0\0\0\0"].concat();
    fields(&mut out, &[count, count]);
    out.extend((directory.len() as u32).to_le_bytes());
    out.extend((body.len() as u32).to_le_bytes());
    out.extend([0, 0]);
    out
}
/// One stored member `a.xml` holding `<a/>`, its central record edited by `edit`.
fn stored(flags: u16, extra: &[u8], edit: impl Fn(&mut Vec<u8>)) -> Vec<u8> {
    let data = b"<a/>";
    let (crc, sizes) = (crc32fast::hash(data), (4, 4));
    let body = [local(b"a.xml", 0, 0, crc, sizes), data.to_vec()].concat();
    let mut record = central(b"a.xml", 0, flags, crc, sizes, 0, extra);
    edit(&mut record);
    end_of(&body, &record, 1)
}
fn plain() -> Vec<u8> {
    stored(0, b"", |_| {})
}
fn read(bytes: &[u8]) -> Read {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.xlsx");
    std::fs::write(&path, bytes).unwrap();
    archive::read_parts(&path).map(|parts| parts.into_iter().collect())
}
fn member(name: &str) -> Read {
    Ok(vec![(name.into(), b"<a/>".to_vec())])
}
fn refused(message: &str) -> Read {
    Err(message.into())
}
fn extra(kind: u16, data: &[u8]) -> Vec<u8> {
    let mut out = vec![];
    fields(&mut out, &[kind, data.len() as u16]);
    out.extend(data);
    out
}

#[test]
fn an_empty_archive_has_no_members() {
    let empty = [b"PK\x05\x06".as_slice(), &[0; 18]].concat();
    assert_eq!(read(&empty), Ok(vec![]));
}

#[test]
fn zip64_extra_fields_replace_only_the_marked_sizes() {
    let sizes = [4u64.to_le_bytes(), 4u64.to_le_bytes()].concat();
    let marked = |record: &mut Vec<u8>| record[20..28].fill(0xff);
    assert_eq!(read(&stored(0, &extra(1, &sizes), marked)), member("a.xml"));
    assert_eq!(
        read(&stored(0, &extra(1, &sizes[..8]), marked)),
        refused("Corrupt zip64 extra field. Compress size not found.")
    );
    // A field longer than the extra data left is refused; a short tail is ignored.
    let mut long = extra(1, &[0; 4]);
    long[2] = 100;
    assert_eq!(
        read(&stored(0, &long, |_| {})),
        refused("Corrupt extra field 0001 (size=100)")
    );
    assert_eq!(read(&stored(0, &[0; 3], |_| {})), member("a.xml"));
    // Other kinds are skipped.
    assert_eq!(
        read(&stored(0, &extra(0x5455, &[1]), |_| {})),
        member("a.xml")
    );
}

#[test]
fn a_unicode_path_field_renames_only_when_it_matches_the_raw_name() {
    let unicode = |version: u8, crc: u32, name: &[u8]| {
        let data = [&[version][..], &crc.to_le_bytes(), name].concat();
        extra(0x7075, &data)
    };
    let crc = crc32fast::hash(b"a.xml");
    assert_eq!(
        read(&stored(0, &unicode(1, crc, "ä.xml".as_bytes()), |_| {})),
        member("ä.xml")
    );
    for ignored in [
        unicode(1, crc, b""),
        unicode(2, crc, b"b.xml"),
        unicode(1, !crc, b"b.xml"),
    ] {
        assert_eq!(read(&stored(0, &ignored, |_| {})), member("a.xml"));
    }
    assert_eq!(
        read(&stored(0, &extra(0x7075, &[1, 0, 0, 0]), |_| {})),
        refused("Corrupt unicode path extra field (0x7075)")
    );
    assert_eq!(
        read(&stored(0, &unicode(1, crc, b"\xff"), |_| {})),
        refused("Corrupt unicode path extra field (0x7075): invalid utf-8 bytes")
    );
}

/// Inserts a ZIP64 end record and locator before the classic end record.
fn with_zip64(mut bytes: Vec<u8>, edit: impl Fn(&mut Vec<u8>)) -> Vec<u8> {
    let end = bytes.len() - 22;
    let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    let (size, offset) = (u64::from(word(end + 12)), u64::from(word(end + 16)));
    let mut record = b"PK\x06\x06".to_vec();
    record.extend(44u64.to_le_bytes());
    record.extend([45, 0, 45, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    for value in [1, 1, size, offset] {
        record.extend(u64::to_le_bytes(value));
    }
    record.extend(b"PK\x06\x07\0\0\0\0");
    record.extend((end as u64).to_le_bytes());
    record.extend(1u32.to_le_bytes());
    edit(&mut record);
    bytes[end + 12..end + 20].fill(0xff);
    bytes.splice(end..end, record);
    bytes
}

#[test]
fn zip64_end_records_are_found_as_zipfile_finds_them() {
    assert_eq!(read(&with_zip64(plain(), |_| {})), member("a.xml"));
    // Data prepended to the archive: the record is where the locator ends, not where it points.
    let prepended = [vec![b'x'; 100], with_zip64(plain(), |_| {})].concat();
    assert_eq!(read(&prepended), member("a.xml"));
    assert_eq!(
        read(&with_zip64(plain(), |record| record[64..72].fill(0xff))),
        refused("Corrupt zip64 end of central directory locator")
    );
    assert_eq!(
        read(&with_zip64(plain(), |record| record[..4].copy_from_slice(b"XXXX"))),
        refused("Zip64 end of central directory record not found")
    );
}

#[test]
fn local_headers_are_checked_in_zipfile_order() {
    let truncated = {
        let bytes = plain();
        let at = bytes.len() as u32 - 10;
        stored(0, b"", |record| {
            record[42..46].copy_from_slice(&at.to_le_bytes())
        })
    };
    assert_eq!(read(&truncated), refused("Truncated file header"));
    for (flags, message) in [
        (0x20, "compressed patched data (flag bit 5)"),
        (0x40, "strong encryption (flag bit 6)"),
        (
            1,
            "File 'a.xml' is encrypted, password required for extraction",
        ),
    ] {
        assert_eq!(read(&stored(flags, b"", |_| {})), refused(message));
    }
    // a's recorded data runs into b's local header.
    let crc = crc32fast::hash(b"<a/>");
    let a = [local(b"a.xml", 0, 0, crc, (4, 4)), b"<a/>".to_vec()].concat();
    let b = [local(b"b.xml", 0, 0, crc, (4, 4)), b"<a/>".to_vec()].concat();
    let directory = [
        central(b"a.xml", 0, 0, crc, (40, 4), 0, b""),
        central(b"b.xml", 0, 0, crc, (4, 4), a.len() as u32, b""),
    ]
    .concat();
    assert_eq!(
        read(&end_of(&[a, b].concat(), &directory, 2)),
        refused("Overlapped entries: 'a.xml' (possible zip bomb)")
    );
}

#[test]
fn unsupported_methods_and_short_data_are_refused() {
    let method = stored(0, b"", |record| record[10] = 12);
    assert_eq!(
        read(&method),
        refused("That compression method is not supported")
    );
    let short = stored(0, b"", |record| record[24] = 5);
    assert_eq!(read(&short), refused("'a.xml' ended before its size"));
}

#[test]
fn members_declaring_more_than_a_gibibyte_in_total_are_refused() {
    const GIB: u32 = 1 << 30;
    let too_large = || refused("ZIP members declare more than 1 GiB of data");
    let declaring = |size: u32| {
        stored(0, b"", |record| {
            record[24..28].copy_from_slice(&size.to_le_bytes())
        })
    };
    assert_eq!(read(&declaring(2 * GIB)), too_large());
    assert_eq!(read(&declaring(GIB + 1)), too_large());
    // The limit itself passes, to the check of the data against its declared size.
    assert_eq!(
        read(&declaring(GIB)),
        refused("'a.xml' ended before its size")
    );
    // The sizes are added up, and a sum past 64 bits is still refused.
    let zip64 = extra(1, &u64::MAX.to_le_bytes());
    // Stored data counts too, as records that declare no size can share it.
    for (sizes, extra) in [
        ((4, GIB), b"".as_slice()),
        ((GIB, 0), b"".as_slice()),
        ((4, u32::MAX), zip64.as_slice()),
    ] {
        let record = |name| central(name, 0, 0, 0, sizes, 0, extra);
        let directory = [record(b"a.xml"), record(b"b.xml")].concat();
        assert_eq!(read(&end_of(b"", &directory, 2)), too_large());
    }
}

#[test]
fn the_writer_refuses_more_members_than_its_classic_directory_holds() {
    let parts = (0..=65_535)
        .map(|n| (format!("{n}.xml"), vec![]))
        .collect::<Parts>();
    assert_eq!(
        archive::deterministic_bytes(&parts).unwrap_err(),
        "ZIP64 archive exceeds the workbook writer's member limit"
    );
}

#[test]
fn the_writer_refuses_a_member_python_would_write_as_zip64() {
    // Zeroed and never read: the allocation stays virtual.
    let parts = Parts::from([("big.bin".to_string(), vec![0; 2_045_222_521])]);
    assert_eq!(
        archive::deterministic_bytes(&parts).unwrap_err(),
        "ZIP64 member is too large"
    );
}
