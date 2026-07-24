use std::{collections::BTreeMap, path::PathBuf};

pub fn get_year(_year: u16) -> Option<Year> {
    let data: Data = serde_json::from_str(
        r#"{
      "latest_year": 2026,
      "years": {
        "2026": {
          "librarys": [
            {
              "static": true,
              "link_as": "wpiHal",
              "version": "2026.1.1",
              "url": "https://frcmaven.wpi.edu/artifactory/wpilib-mvn-release-local/edu/wpi/first/hal/hal-cpp/2026.1.1/hal-cpp-2026.1.1-linuxathenastatic.zip!/linux/athena/static/libwpiHal.a",
              "save_as": "libwpiHal.a"
            },
            {
              "static": true,
              "link_as": "wpiutil",
              "version": "2026.1.1",
              "url": "https://frcmaven.wpi.edu/artifactory/wpilib-mvn-release-local/edu/wpi/first/wpiutil/wpiutil-cpp/2026.1.1/wpiutil-cpp-2026.1.1-linuxathenastatic.zip!/linux/athena/static/libwpiutil.a",
              "save_as": "libwpiutil.a"
            },
            {
              "static": false,
              "link_as": "RoboRIO_FRC_ChipObject",
              "version": "2026.1.0",
              "url": "https://frcmaven.wpi.edu/artifactory/wpilib-mvn-release-local/edu/wpi/first/ni-libraries/chipobject/2026.1.0/chipobject-2026.1.0-linuxathena.zip!/linux/athena/shared/libRoboRIO_FRC_ChipObject.so.26.0.0",
              "save_as": "libRoboRIO_FRC_ChipObject.so"
            },
            {
              "static": false,
              "link_as": "FRC_NetworkCommunication",
              "version": "2026.1.0",
              "url": "https://frcmaven.wpi.edu/artifactory/wpilib-mvn-release-local/edu/wpi/first/ni-libraries/netcomm/2026.1.0/netcomm-2026.1.0-linuxathena.zip!/linux/athena/shared/libFRC_NetworkCommunication.so.26.0.0",
              "save_as": "libFRC_NetworkCommunication.so"
            },
            {
              "static": false,
              "link_as": "embcamshim",
              "version": "2026.1.0",
              "url": "https://frcmaven.wpi.edu/artifactory/wpilib-mvn-release-local/edu/wpi/first/ni-libraries/runtime/2026.1.0/runtime-2026.1.0-linuxathena.zip!/linux/athena/shared/libembcanshim.so",
              "save_as": "libembcamshim.so"
            },
            {
              "static": false,
              "link_as": "fpgalvshim",
              "version": "2026.1.0",
              "url": "https://frcmaven.wpi.edu/artifactory/wpilib-mvn-release-local/edu/wpi/first/ni-libraries/runtime/2026.1.0/runtime-2026.1.0-linuxathena.zip!/linux/athena/shared/libfpgalvshim.so",
              "save_as": "libfpgalvshim.so"
            },
            {
              "static": false,
              "link_as": "visa",
              "version": "2026.1.0",
              "url": "https://frcmaven.wpi.edu/artifactory/wpilib-mvn-release-local/edu/wpi/first/ni-libraries/visa/2026.1.0/visa-2026.1.0-linuxathena.zip!/linux/athena/shared/libvisa.so.23.3.0",
              "save_as": "libvisa.so"
            }
          ],
          "transcribe": [
            {
              "fetch_method": {
                "git": {
                  "url": "https://github.com/wpilibsuite/allwpilib.git",
                  "tag": "v2026.1.1"
                }
              },
              "compile_instructions": [
                {
                  "headers": ["hal/src/main/native/include/wpi/hal/HAL.h"],
                  "includes": [
                    "hal/src/main/native/include/",
                    "hal/src/generated/main/native/include",
                    "wpiutil/src/main/native/include"
                  ],
                  "allow_list": ["HAL_.*"],
                  "save_as": "bindings/wpilib.rs"
                }
              ],
            }
          ]
        }
      }
    }"#,
    ).ok()?;
    println!("{:?}", data);
    None
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize)]
pub struct Data {
    latest_year: u16,
    years: BTreeMap<u16, Year>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize)]
pub struct Year {
    librarys: Vec<Library>,
    transcribe: Vec<Transcribe>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize)]
pub struct Library {
    #[serde(rename = "static")]
    statically_linked: bool,
    link_as: String,
    version: String,
    url: String,
    save_as: String,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize)]
pub struct Transcribe {
    fetch: Fetch,
    compile_instructions: Vec<CompileInstruction>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize)]
pub enum Fetch {
    #[serde(rename = "git")]
    Git { url: String, tag: String },
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize)]
pub struct CompileInstruction {
    headers: Vec<PathBuf>,
    includes: Vec<PathBuf>,
    allow_list: Vec<String>,
    save_as: String,
}
