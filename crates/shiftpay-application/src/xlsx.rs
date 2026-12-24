use std::fmt::Write as _;

pub struct ExcelPaycheckData {
    pub title: String,
    pub profile_name: String,
    pub period_label: String,
    pub status_label: String,
    pub note: String,
    pub generated_at_label: String,
    pub currency_symbol: String,
    pub total_worked_hours: String,
    pub total_regular_hours: String,
    pub total_overtime_hours: String,
    pub regular_pay_num: String,
    pub overtime_pay_num: String,
    pub total_pay_num: String,
    pub rows: Vec<ExcelShiftRow>,
}

pub struct ExcelShiftRow {
    pub date_label: String,
    pub time_range_label: String,
    pub worked_hours_num: String,
    pub regular_hours_num: String,
    pub overtime_hours_num: String,
    pub unpaid_break_mins: i64,
    pub rate_display: String,
    pub total_pay_num: String,
    pub notes: String,
}

pub fn build_paycheck_xlsx_base64(data: &ExcelPaycheckData) -> String {
    let bytes = build_paycheck_xlsx_bytes(data);
    base64_encode(&bytes)
}

pub fn build_paycheck_xlsx_bytes(data: &ExcelPaycheckData) -> Vec<u8> {
    let sheet_xml = build_sheet_xml(data);
    let styles_xml = build_styles_xml(&data.currency_symbol);

    let entries: [(&str, &[u8]); 6] = [
        ("[Content_Types].xml", CONTENT_TYPES_XML.as_bytes()),
        ("_rels/.rels", ROOT_RELS_XML.as_bytes()),
        ("xl/workbook.xml", WORKBOOK_XML.as_bytes()),
        ("xl/_rels/workbook.xml.rels", WORKBOOK_RELS_XML.as_bytes()),
        ("xl/styles.xml", styles_xml.as_bytes()),
        ("xl/worksheets/sheet1.xml", sheet_xml.as_bytes()),
    ];

    build_stored_zip(&entries)
}

fn build_sheet_xml(data: &ExcelPaycheckData) -> String {
    let mut xml = String::with_capacity(8192);
    xml.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
    xml.push_str(r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">"#);
    xml.push_str(
        r#"<cols>"#,
    );
    let widths = [16.0, 24.0, 13.0, 13.0, 14.0, 16.0, 14.0, 15.0, 28.0];
    for (idx, w) in widths.iter().enumerate() {
        let col = idx + 1;
        let _ = write!(
            xml,
            r#"<col min="{col}" max="{col}" width="{w}" customWidth="1"/>"#
        );
    }
    xml.push_str("</cols><sheetData>");

    // Row 1: Title
    push_text_row(&mut xml, 1, &[("A", &data.title, 1)]);
    // Row 2: Subtitle / Profile
    push_text_row(
        &mut xml,
        2,
        &[
            ("A", "Work Profile", 2),
            ("B", &data.profile_name, 0),
            ("D", "Status", 2),
            ("E", &data.status_label, 2),
        ],
    );
    // Row 3: Period
    push_text_row(
        &mut xml,
        3,
        &[
            ("A", "Pay Period", 2),
            ("B", &data.period_label, 0),
            ("D", "Exported", 2),
            ("E", &data.generated_at_label, 0),
        ],
    );
    // Row 4: Note (if any)
    let note_display = if data.note.trim().is_empty() {
        "—".to_string()
    } else {
        data.note.trim().to_string()
    };
    push_text_row(
        &mut xml,
        4,
        &[("A", "Payroll Note", 2), ("B", &note_display, 0)],
    );

    // Row 6-8: Summary Totals Block
    push_text_row(&mut xml, 6, &[("A", "Paycheck Summary", 3)]);
    let _ = write!(xml, r#"<row r="7">"#);
    push_inline_str(&mut xml, "A7", "Total Worked (hrs)", 2);
    push_num(&mut xml, "B7", &data.total_worked_hours, 4);
    push_inline_str(&mut xml, "D7", "Regular Pay", 2);
    push_num(&mut xml, "E7", &data.regular_pay_num, 5);
    xml.push_str("</row>");

    let _ = write!(xml, r#"<row r="8">"#);
    push_inline_str(&mut xml, "A8", "Regular / OT (hrs)", 2);
    push_num(&mut xml, "B8", &data.total_regular_hours, 4);
    push_num(&mut xml, "C8", &data.total_overtime_hours, 4);
    push_inline_str(&mut xml, "D8", "Overtime Pay", 2);
    push_num(&mut xml, "E8", &data.overtime_pay_num, 5);
    xml.push_str("</row>");

    let _ = write!(xml, r#"<row r="9">"#);
    push_inline_str(&mut xml, "A9", "Total Shifts", 2);
    push_num(&mut xml, "B9", &data.rows.len().to_string(), 6);
    push_inline_str(&mut xml, "D9", "Total Pay", 3);
    push_num(&mut xml, "E9", &data.total_pay_num, 7);
    xml.push_str("</row>");

    // Row 11: Table Header
    let header_row = 11usize;
    push_text_row(
        &mut xml,
        header_row,
        &[
            ("A", "Date", 3),
            ("B", "Time Range", 3),
            ("C", "Worked (hrs)", 3),
            ("D", "Regular (hrs)", 3),
            ("E", "Overtime (hrs)", 3),
            ("F", "Unpaid Break (m)", 3),
            ("G", "Hourly Rate", 3),
            ("H", "Total Pay", 3),
            ("I", "Notes", 3),
        ],
    );

    let first_data_row = header_row + 1;
    for (idx, row) in data.rows.iter().enumerate() {
        let r = first_data_row + idx;
        let _ = write!(xml, r#"<row r="{r}">"#);
        push_inline_str(&mut xml, &format!("A{r}"), &row.date_label, 0);
        push_inline_str(&mut xml, &format!("B{r}"), &row.time_range_label, 0);
        push_num(&mut xml, &format!("C{r}"), &row.worked_hours_num, 4);
        push_num(&mut xml, &format!("D{r}"), &row.regular_hours_num, 4);
        push_num(&mut xml, &format!("E{r}"), &row.overtime_hours_num, 4);
        push_num(&mut xml, &format!("F{r}"), &row.unpaid_break_mins.to_string(), 6);
        push_inline_str(&mut xml, &format!("G{r}"), &row.rate_display, 0);
        push_num(&mut xml, &format!("H{r}"), &row.total_pay_num, 5);
        push_inline_str(&mut xml, &format!("I{r}"), &row.notes, 0);
        xml.push_str("</row>");
    }

    // Footer row with =SUM(...) formulas
    let last_data_row = if data.rows.is_empty() {
        first_data_row
    } else {
        first_data_row + data.rows.len() - 1
    };
    let total_row = first_data_row + data.rows.len();
    let _ = write!(xml, r#"<row r="{total_row}">"#);
    push_inline_str(&mut xml, &format!("A{total_row}"), "TOTAL", 3);
    push_inline_str(
        &mut xml,
        &format!("B{total_row}"),
        &format!("{} shift(s)", data.rows.len()),
        2,
    );
    if data.rows.is_empty() {
        push_num(&mut xml, &format!("C{total_row}"), "0", 4);
        push_num(&mut xml, &format!("D{total_row}"), "0", 4);
        push_num(&mut xml, &format!("E{total_row}"), "0", 4);
        push_num(&mut xml, &format!("F{total_row}"), "0", 6);
        push_num(&mut xml, &format!("H{total_row}"), "0", 7);
    } else {
        push_formula(
            &mut xml,
            &format!("C{total_row}"),
            &format!("SUM(C{first_data_row}:C{last_data_row})"),
            &data.total_worked_hours,
            4,
        );
        push_formula(
            &mut xml,
            &format!("D{total_row}"),
            &format!("SUM(D{first_data_row}:D{last_data_row})"),
            &data.total_regular_hours,
            4,
        );
        push_formula(
            &mut xml,
            &format!("E{total_row}"),
            &format!("SUM(E{first_data_row}:E{last_data_row})"),
            &data.total_overtime_hours,
            4,
        );
        let total_break: i64 = data.rows.iter().map(|r| r.unpaid_break_mins).sum();
        push_formula(
            &mut xml,
            &format!("F{total_row}"),
            &format!("SUM(F{first_data_row}:F{last_data_row})"),
            &total_break.to_string(),
            6,
        );
        push_formula(
            &mut xml,
            &format!("H{total_row}"),
            &format!("SUM(H{first_data_row}:H{last_data_row})"),
            &data.total_pay_num,
            7,
        );
    }
    xml.push_str("</row>");

    xml.push_str("</sheetData></worksheet>");
    xml
}

fn push_text_row(xml: &mut String, row_idx: usize, cells: &[(&str, &str, u32)]) {
    let _ = write!(xml, r#"<row r="{row_idx}">"#);
    for (col, text, style) in cells {
        let cell_ref = format!("{col}{row_idx}");
        push_inline_str(xml, &cell_ref, text, *style);
    }
    xml.push_str("</row>");
}

fn push_inline_str(xml: &mut String, cell_ref: &str, text: &str, style: u32) {
    let escaped = xml_escape(text);
    let _ = write!(
        xml,
        r#"<c r="{cell_ref}" s="{style}" t="inlineStr"><is><t>{escaped}</t></is></c>"#
    );
}

fn push_num(xml: &mut String, cell_ref: &str, value: &str, style: u32) {
    let clean = value.trim();
    let _ = write!(xml, r#"<c r="{cell_ref}" s="{style}"><v>{clean}</v></c>"#);
}

fn push_formula(xml: &mut String, cell_ref: &str, formula: &str, cached: &str, style: u32) {
    let _ = write!(
        xml,
        r#"<c r="{cell_ref}" s="{style}"><f>{formula}</f><v>{cached}</v></c>"#
    );
}

fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn build_styles_xml(currency_symbol: &str) -> String {
    let sym = xml_escape(currency_symbol);
    // Style indices:
    // 0: default text
    // 1: title (bold 14pt)
    // 2: label (bold 11pt)
    // 3: table/section header (bold 11pt, warm yellow fill #FFF3CC)
    // 4: hours decimal 0.00
    // 5: currency #,##0.00
    // 6: integer #,##0
    // 7: bold currency total (yellow fill + bold + currency)
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <numFmts count="2">
    <numFmt numFmtId="164" formatCode="0.00"/>
    <numFmt numFmtId="165" formatCode="&quot;{sym}&quot;#,##0.00"/>
  </numFmts>
  <fonts count="3">
    <font><sz val="11"/><name val="Calibri"/></font>
    <font><b/><sz val="14"/><name val="Calibri"/></font>
    <font><b/><sz val="11"/><name val="Calibri"/></font>
  </fonts>
  <fills count="4">
    <fill><patternFill patternType="none"/></fill>
    <fill><patternFill patternType="gray125"/></fill>
    <fill><patternFill patternType="solid"><fgColor rgb="FFFFF3CC"/></patternFill></fill>
    <fill><patternFill patternType="solid"><fgColor rgb="FFE6FAF3"/></patternFill></fill>
  </fills>
  <borders count="2">
    <border/>
    <border><bottom style="thin"><color rgb="FF1F2937"/></bottom></border>
  </borders>
  <cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs>
  <cellXfs count="8">
    <xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/>
    <xf numFmtId="0" fontId="1" fillId="0" borderId="0" xfId="0"/>
    <xf numFmtId="0" fontId="2" fillId="0" borderId="0" xfId="0"/>
    <xf numFmtId="0" fontId="2" fillId="2" borderId="1" xfId="0" applyFill="1" applyFont="1" applyBorder="1"/>
    <xf numFmtId="164" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/>
    <xf numFmtId="165" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/>
    <xf numFmtId="3" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/>
    <xf numFmtId="165" fontId="2" fillId="3" borderId="1" xfId="0" applyNumberFormat="1" applyFont="1" applyFill="1" applyBorder="1"/>
  </cellXfs>
</styleSheet>"#
    )
}

const CONTENT_TYPES_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
  <Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>
</Types>"#;

const ROOT_RELS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#;

const WORKBOOK_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
    <sheet name="Paycheck Slip" sheetId="1" r:id="rId1"/>
  </sheets>
</workbook>"#;

const WORKBOOK_RELS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>"#;

fn build_stored_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central_dir = Vec::new();

    for (name, data) in entries {
        let name_bytes = name.as_bytes();
        let crc = crc32(data);
        let size = data.len() as u32;
        let offset = out.len() as u32;

        // Local file header
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&0u16.to_le_bytes()); // method 0 = stored
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0x5421u16.to_le_bytes()); // mod date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

        // Central directory header
        central_dir.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central_dir.extend_from_slice(&20u16.to_le_bytes()); // version made by
        central_dir.extend_from_slice(&20u16.to_le_bytes()); // version needed
        central_dir.extend_from_slice(&0u16.to_le_bytes()); // flags
        central_dir.extend_from_slice(&0u16.to_le_bytes()); // method 0
        central_dir.extend_from_slice(&0u16.to_le_bytes()); // mod time
        central_dir.extend_from_slice(&0x5421u16.to_le_bytes()); // mod date
        central_dir.extend_from_slice(&crc.to_le_bytes());
        central_dir.extend_from_slice(&size.to_le_bytes());
        central_dir.extend_from_slice(&size.to_le_bytes());
        central_dir.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes()); // extra len
        central_dir.extend_from_slice(&0u16.to_le_bytes()); // comment len
        central_dir.extend_from_slice(&0u16.to_le_bytes()); // disk number
        central_dir.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        central_dir.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        central_dir.extend_from_slice(&offset.to_le_bytes());
        central_dir.extend_from_slice(name_bytes);
    }

    let cd_offset = out.len() as u32;
    let cd_size = central_dir.len() as u32;
    let count = entries.len() as u16;
    out.extend_from_slice(&central_dir);

    // End of central directory
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320u32 & mask);
        }
    }
    !crc
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;

        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}
