use serde::{Deserialize, Serialize};

/// QQCustomFace will convert the custom qq face to standard emoji as much as possible.
/// If the face is deeply customized, it will just return the expressed meaning string.
/// 表情 CQ 码 ID 表: https://github.com/kyubotics/coolq-http-api/wiki/%E8%A1%A8%E6%83%85-CQ-%E7%A0%81-ID-%E8%A1%A8
#[derive(Debug, Clone)]
pub struct QQCustomFace(String);

// FIXME(xylonx): Fill the map array with the actual mapping
const FACE_CODE_MAP: [&str; 222] = ["Unknown face"; 222];

impl<'de> Deserialize<'de> for QQCustomFace {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw_str: &str = Deserialize::deserialize(deserializer)?;
        let face_code = raw_str.parse::<usize>().map_err(|e| {
            serde::de::Error::custom(format!("Invalid face code: {raw_str}: err={e}"))
        })?;

        let parsed = match face_code {
            0..221 => FACE_CODE_MAP[face_code].to_string(),
            face_code => format!("Unknown face code: {}", face_code),
        };
        Ok(QQCustomFace(parsed))
    }
}

impl Serialize for QQCustomFace {
    fn serialize<S>(&self, _: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        Err(serde::ser::Error::custom(format!(
            "Serialize unserializable field: QQCustomFace: {}. Should use emoji directly",
            self.0
        )))
    }
}
