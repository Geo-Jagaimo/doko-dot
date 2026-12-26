use std::fmt;

// QGIS で書き出した形の上限（横 30 × 縦 15）と合わせる
pub(crate) const SHAPE_COLS: usize = 30;
pub(crate) const SHAPE_ROWS: usize = 15;

const PREFECTURES_CSV: &str = include_str!("../data/prefectures.csv");

// include_str! にはリテラルしか渡せないので、コードの一覧からパスを組み立てる
macro_rules! shapes {
    ($($code:literal),* $(,)?) => {
        [$(($code, include_str!(concat!("../data/shapes/", $code, ".txt")))),*]
    };
}

const SHAPES: [(&str, &str); 47] = shapes!(
    "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12", "13", "14", "15", "16",
    "17", "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28", "29", "30", "31", "32",
    "33", "34", "35", "36", "37", "38", "39", "40", "41", "42", "43", "44", "45", "46", "47",
);

const LAND: char = '#';
const SEA: char = '.';

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shape {
    width: usize,
    height: usize,
    land: Vec<bool>,
}

impl Shape {
    pub fn parse(text: &str) -> Result<Self, DataError> {
        let rows: Vec<&str> = text.lines().filter(|line| !line.is_empty()).collect();
        let width = rows.first().map_or(0, |row| row.chars().count());
        if width == 0 {
            return Err(DataError::new("形が空です"));
        }
        let height = rows.len();
        if width > SHAPE_COLS || height > SHAPE_ROWS {
            return Err(DataError::new(format!(
                "地図のサイズ（{width}×{height}）が上限（{SHAPE_COLS}×{SHAPE_ROWS}）を超えています"
            )));
        }
        let mut land = Vec::with_capacity(width * height);
        for row in &rows {
            if row.chars().count() != width {
                return Err(DataError::new("行の長さがそろっていません"));
            }
            for cell in row.chars() {
                land.push(match cell {
                    LAND => true,
                    SEA => false,
                    other => return Err(DataError::new(format!("想定外の文字です: {other:?}"))),
                });
            }
        }
        if !land.contains(&true) {
            return Err(DataError::new("陸のセルがありません"));
        }
        Ok(Self {
            width,
            height,
            land,
        })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn land_count(&self) -> usize {
        self.land.iter().filter(|land| **land).count()
    }

    // この並び順（上の行から、各行は左から）が、そのまま形の現れる順になる
    pub fn land_cells(&self) -> Vec<(usize, usize)> {
        self.land
            .iter()
            .enumerate()
            .filter(|(_, land)| **land)
            .map(|(index, _)| (index % self.width, index / self.width))
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prefecture {
    pub code: String,
    pub name_ja: String,
    // 画面にはこちらを出す。Clione は 1 セル 1 文字で描くので、全角の name_ja は列がずれる
    pub name_en: String,
    pub shape: Shape,
}

pub fn load() -> Result<Vec<Prefecture>, DataError> {
    let prefectures: Vec<Prefecture> = PREFECTURES_CSV
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let fields: Vec<&str> = line.split(',').map(str::trim).collect();
            let [code, name_ja, name_en] = fields[..] else {
                return Err(DataError::new(format!("CSV の行が読めません: {line}")));
            };
            let (_, text) = SHAPES
                .iter()
                .find(|(shape_code, _)| *shape_code == code)
                .ok_or_else(|| DataError::new(format!("{code} の形がありません")))?;
            let shape = Shape::parse(text)
                .map_err(|error| DataError::new(format!("{code}.txt: {error}")))?;
            Ok(Prefecture {
                code: code.to_owned(),
                name_ja: name_ja.to_owned(),
                name_en: name_en.to_owned(),
                shape,
            })
        })
        .collect::<Result<_, _>>()?;
    if prefectures.len() != SHAPES.len() {
        return Err(DataError::new(format!(
            "都道府県が {} 件あります（47 件のはず）",
            prefectures.len()
        )));
    }
    Ok(prefectures)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataError(String);

impl DataError {
    fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for DataError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for DataError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_47_prefectures_load_within_the_30_by_15_frame() {
        let prefectures = load().unwrap();
        assert_eq!(prefectures.len(), 47);
        for (index, prefecture) in prefectures.iter().enumerate() {
            assert_eq!(prefecture.code, format!("{:02}", index + 1));
            assert!(prefecture.name_en.is_ascii(), "{}", prefecture.name_en);
            assert!(prefecture.shape.width() <= 30);
            assert!(prefecture.shape.height() <= 15);
            assert!(prefecture.shape.land_count() > 0);
        }
    }

    #[test]
    fn a_shape_can_fill_the_entire_frame() {
        let shape = Shape::parse(&format!("{}\n", "#".repeat(30)).repeat(15)).unwrap();
        assert_eq!(shape.land_count(), 450);
        assert_eq!(shape.land_cells().last(), Some(&(29, 14)));
    }

    #[test]
    fn shapes_exceeding_either_frame_dimension_are_rejected() {
        for text in ["#".repeat(31), "#\n".repeat(16)] {
            assert!(Shape::parse(&text).is_err());
        }
    }

    #[test]
    fn land_cells_run_from_the_top_row_and_left_to_right() {
        let shape = Shape::parse(".#.\n##.\n").unwrap();
        assert_eq!(shape.land_cells(), vec![(1, 0), (0, 1), (1, 1)]);
        assert_eq!(shape.land_count(), 3);
    }

    #[test]
    fn unexpected_characters_are_rejected() {
        assert!(Shape::parse("#x#\n").is_err());
        assert!(Shape::parse("##\n#\n").is_err());
        assert!(Shape::parse("...\n").is_err());
    }
}
