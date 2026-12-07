//! UI languages. Korean is the source text; the table maps it to the others.
//! Generated from one ko/en/zh/ja list shared with the Mac build (Sources/Lang.swift).
use std::sync::atomic::{AtomicUsize, Ordering};

pub const NAMES: [&str; 4] = ["한국어", "English", "简体中文", "日本語"];
const CODES: [&str; 4] = ["ko", "en", "zh", "ja"];

static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn current() -> usize {
    CURRENT.load(Ordering::Relaxed)
}

pub fn set(lang: usize) {
    CURRENT.store(lang.min(3), Ordering::Relaxed);
}

/// Index for a code like "ja" or a locale like "zh-CN"; anything unknown is English.
pub fn from_code(code: &str) -> usize {
    CODES.iter().position(|c| code.to_lowercase().starts_with(c)).unwrap_or(1)
}

pub fn code(lang: usize) -> &'static str {
    CODES[lang.min(3)]
}

pub fn translate(ko: &'static str, lang: usize) -> &'static str {
    if lang == 0 {
        return ko;
    }
    TABLE.iter().find(|(k, _)| *k == ko).map_or(ko, |(_, t)| t[(lang - 1).min(2)])
}

pub fn t(ko: &'static str) -> &'static str {
    translate(ko, current())
}

/// Translate and fill `{}` placeholders in order.
pub fn tf(ko: &'static str, args: &[&str]) -> String {
    let mut text = t(ko).to_string();
    for a in args {
        if let Some(i) = text.find("{}") {
            text.replace_range(i..i + 2, a);
        }
    }
    text
}

static TABLE: &[(&str, [&str; 3])] = &[
    ("점프!", ["Jump!", "跳！", "ジャンプ！"]),
    ("재우기", ["Sleep", "睡觉", "寝かせる"]),
    ("일어나기", ["Stand up", "站起来", "立ち上がる"]),
    ("앉기", ["Sit", "坐下", "座る"]),
    ("창 올라가기", ["Climb window", "爬上窗口", "ウィンドウに登る"]),
    ("창에 매달리기", ["Hang from window", "挂在窗口下", "ウィンドウにぶら下がる"]),
    ("모두 캐릭터 변경", ["Change all characters", "更换全部角色", "全員のキャラクターを変更"]),
    ("캐릭터 변경", ["Change character", "更换角色", "キャラクターを変更"]),
    ("친구 추가", ["Add friend", "添加伙伴", "仲間を追加"]),
    ("이 캐릭터만 들어가기", ["Put away this one", "只收起这个角色", "このキャラだけしまう"]),
    ("이 캐릭터 빼고 다 들어가기", ["Put away all others", "收起其他角色", "ほかのキャラをしまう"]),
    ("들어가기", ["Put away", "收起", "しまう"]),
    ("친구들 들어가기", ["Put away friends", "收起伙伴", "仲間をしまう"]),
    ("가져오는 중…", ["Importing…", "正在导入…", "読み込み中…"]),
    ("가져오기…", ["Import…", "导入…", "読み込む…"]),
    ("지우기", ["Delete", "删除", "削除"]),
    ("캐릭터 폴더 열기", ["Open character folder", "打开角色文件夹", "キャラクターフォルダを開く"]),
    ("내 캐릭터", ["My characters", "我的角色", "マイキャラクター"]),
    ("윈도우 시작할 때 자동 실행", ["Start with Windows", "开机时自动启动", "Windows 起動時に自動実行"]),
    ("종료", ["Quit", "退出", "終了"]),
    ("언어", ["Language", "语言", "言語"]),
    ("구르기", ["Roll", "打滚", "転がる"]),
    ("하악질", ["Hiss", "哈气", "シャーッ"]),
    ("싸우기", ["Fight", "打架", "けんか"]),
    ("공 넣기", ["Put ball away", "收起球", "ボールをしまう"]),
    ("공 꺼내기", ["Take out ball", "拿出球", "ボールを出す"]),
    ("캐릭터 가져오기", ["Import character", "导入角色", "キャラクターを読み込む"]),
    ("Aseprite 파일, 또는 Aseprite에서 내보낸 스프라이트 시트의 .json을 골라 주세요.\n필요한 태그: Walk_Left, Walk_Right, Front_Idle, Fall_Down", ["Choose an Aseprite file, or the .json of a sprite sheet exported from Aseprite.\nRequired tags: Walk_Left, Walk_Right, Front_Idle, Fall_Down", "请选择 Aseprite 文件，或从 Aseprite 导出的精灵表 .json。\n需要的标签：Walk_Left、Walk_Right、Front_Idle、Fall_Down", "Aseprite ファイル、または Aseprite で書き出したスプライトシートの .json を選んでください。\n必要なタグ: Walk_Left, Walk_Right, Front_Idle, Fall_Down"]),
    ("필요한 태그", ["Required tags", "需要的标签", "必要なタグ"]),
    ("캐릭터 파일", ["Character files", "角色文件", "キャラクターファイル"]),
    ("모든 파일", ["All files", "所有文件", "すべてのファイル"]),
    ("캐릭터 이름", ["Character name", "角色名称", "キャラクター名"]),
    ("메뉴에 보일 이름을 적어 주세요.", ["Enter the name to show in the menu.", "请输入菜单中显示的名称。", "メニューに表示する名前を入力してください。"]),
    ("가져오기", ["Import", "导入", "読み込む"]),
    ("취소", ["Cancel", "取消", "キャンセル"]),
    ("캐릭터", ["Character", "角色", "キャラクター"]),
    ("'{}' 캐릭터를 가져오지 못했어요", ["Couldn't import '{}'", "无法导入角色“{}”", "「{}」を読み込めませんでした"]),
    ("변환한 파일을 읽지 못했어요.", ["Couldn't read the converted file.", "无法读取转换后的文件。", "変換したファイルを読み込めませんでした。"]),
    ("'{}' 캐릭터를 지울까요?", ["Delete '{}'?", "要删除角色“{}”吗？", "「{}」を削除しますか？"]),
    ("캐릭터 폴더에 넣어 둔 원본(.aseprite)도 같이 지워져요. 다른 곳에 있던 원본은 그대로 남아요.", ["The original (.aseprite) in the character folder is deleted too. Originals elsewhere are kept.", "角色文件夹里的原文件（.aseprite）也会一起删除。其他位置的原文件会保留。", "キャラクターフォルダ内の元ファイル（.aseprite）も削除されます。ほかの場所の元ファイルはそのまま残ります。"]),
    ("캐릭터를 읽지 못했어요", ["Couldn't load the character", "无法读取角色", "キャラクターを読み込めませんでした"]),
    ("자동 실행 설정을 바꾸지 못했어요.", ["Couldn't change the startup setting.", "无法更改自动启动设置。", "自動実行の設定を変更できませんでした。"]),
    ("PetQuest를 시작하지 못했어요.", ["PetQuest couldn't start.", "PetQuest 无法启动。", "PetQuest を起動できませんでした。"]),
    ("Direct2D를 시작하지 못했어요", ["Couldn't start Direct2D", "无法启动 Direct2D", "Direct2D を開始できませんでした"]),
    ("캐릭터 가져오는 중…", ["Importing character…", "正在导入角色…", "キャラクターを読み込み中…"]),
    ("변환 중…", ["Converting…", "转换中…", "変換中…"]),
    ("변환 실패", ["Conversion failed", "转换失败", "変換に失敗しました"]),
    ("바꿀 수 없는 파일이에요", ["Can't convert this file", "无法转换此文件", "変換できないファイルです"]),
    ("이미지를 읽지 못했어요.", ["Couldn't read the image.", "无法读取图片。", "画像を読み込めませんでした。"]),
    ("이미지를 저장하지 못했어요.", ["Couldn't save the image.", "无法保存图片。", "画像を保存できませんでした。"]),
    ("{} 파일을 만들 수 없어요.", ["Can't create a {} file.", "无法创建 {} 文件。", "{} ファイルを作成できません。"]),
    ("이 이미지는 너무 커서 바꿀 수 없어요.", ["This image is too large to convert.", "图片太大，无法转换。", "画像が大きすぎて変換できません。"]),
    ("PDF를 만들 수 없어요.", ["Can't create the PDF.", "无法创建 PDF。", "PDF を作成できません。"]),
    ("사진에서 사람이나 물건을 찾지 못했어요.", ["No person or object found in the photo.", "照片中未找到人或物体。", "写真に人や物が見つかりませんでした。"]),
    ("배경을 지우지 못했어요.", ["Couldn't remove the background.", "无法去除背景。", "背景を削除できませんでした。"]),
    ("동영상을 읽지 못했어요.", ["Couldn't read the video.", "无法读取视频。", "動画を読み込めませんでした。"]),
    ("GIF를 만들 수 없어요.", ["Can't create the GIF.", "无法创建 GIF。", "GIF を作成できません。"]),
    ("GIF를 저장하지 못했어요.", ["Couldn't save the GIF.", "无法保存 GIF。", "GIF を保存できませんでした。"]),
    ("문서를 읽지 못했어요.", ["Couldn't read the document.", "无法读取文档。", "文書を読み込めませんでした。"]),
    ("PDF를 저장하지 못했어요.", ["Couldn't save the PDF.", "无法保存 PDF。", "PDF を保存できませんでした。"]),
    ("LibreOffice가 설치되어 있지 않아요.", ["LibreOffice is not installed.", "未安装 LibreOffice。", "LibreOffice がインストールされていません。"]),
    ("이 HWP는 열 수 없어요 (HWP 97만 지원).", ["Can't open this HWP (only HWP 97 is supported).", "无法打开此 HWP（仅支持 HWP 97）。", "この HWP は開けません（HWP 97 のみ対応）。"]),
    ("LibreOffice가 변환하지 못했어요.", ["LibreOffice couldn't convert it.", "LibreOffice 转换失败。", "LibreOffice で変換できませんでした。"]),
    ("PDF를 읽지 못했어요.", ["Couldn't read the PDF.", "无法读取 PDF。", "PDF を読み込めませんでした。"]),
    ("PDF를 그리지 못했어요.", ["Couldn't render the PDF.", "无法渲染 PDF。", "PDF を描画できませんでした。"]),
    ("PDF에서 글자를 찾지 못했어요.", ["No text found in the PDF.", "PDF 中未找到文字。", "PDF に文字が見つかりませんでした。"]),
    ("Audiveris와 MuseScore가 필요해요.", ["Audiveris and MuseScore are required.", "需要 Audiveris 和 MuseScore。", "Audiveris と MuseScore が必要です。"]),
    ("악보를 인식하지 못했어요.", ["Couldn't recognize the sheet music.", "无法识别乐谱。", "楽譜を認識できませんでした。"]),
    ("MuseScore가 악보를 만들지 못했어요.", ["MuseScore couldn't create the score.", "MuseScore 无法生成乐谱。", "MuseScore で楽譜を作成できませんでした。"]),
    ("MuseScore가 설치되어 있지 않아요.", ["MuseScore is not installed.", "未安装 MuseScore。", "MuseScore がインストールされていません。"]),
    ("MuseScore가 PDF를 만들지 못했어요.", ["MuseScore couldn't create the PDF.", "MuseScore 无法生成 PDF。", "MuseScore で PDF を作成できませんでした。"]),
    ("임시 폴더를 만들지 못했어요", ["Couldn't create a temp folder", "无法创建临时文件夹", "一時フォルダを作成できませんでした"]),
    ("LibreOffice를 실행하지 못했어요", ["Couldn't run LibreOffice", "无法运行 LibreOffice", "LibreOffice を実行できませんでした"]),
    ("Audiveris를 실행하지 못했어요", ["Couldn't run Audiveris", "无法运行 Audiveris", "Audiveris を実行できませんでした"]),
    ("MuseScore를 실행하지 못했어요", ["Couldn't run MuseScore", "无法运行 MuseScore", "MuseScore を実行できませんでした"]),
    ("'Microsoft Print to PDF' 프린터가 없어서 PDF를 만들 수 없어요.", ["Can't create the PDF: the 'Microsoft Print to PDF' printer is missing.", "缺少“Microsoft Print to PDF”打印机，无法创建 PDF。", "「Microsoft Print to PDF」プリンターがないため PDF を作成できません。"]),
    ("PDF 만들기를 시작하지 못했어요.", ["Couldn't start creating the PDF.", "无法开始创建 PDF。", "PDF の作成を開始できませんでした。"]),
    ("파일을 저장하지 못했어요", ["Couldn't save the file", "无法保存文件", "ファイルを保存できませんでした"]),
    ("GIF로 만들 그림이 없어요.", ["No images to make a GIF from.", "没有可生成 GIF 的图片。", "GIF にする画像がありません。"]),
    ("이 이미지는 너무 커서 GIF로 바꿀 수 없어요.", ["This image is too large for a GIF.", "图片太大，无法转为 GIF。", "画像が大きすぎて GIF にできません。"]),
    ("프레임 크기가 서로 달라요.", ["Frames have different sizes.", "帧的尺寸不一致。", "フレームのサイズが揃っていません。"]),
    ("Aseprite 앱을 찾지 못했어요.\nAseprite에서 [파일 → 스프라이트 시트 내보내기]로 PNG와 JSON(배열, 태그 포함)을 만든 뒤 그 .json 파일을 골라 주세요.", ["Couldn't find the Aseprite app.\nIn Aseprite, use [File → Export Sprite Sheet] to make a PNG and JSON (Array, with Tags), then choose that .json file.", "未找到 Aseprite 应用。\n请在 Aseprite 中用 [文件 → 导出精灵表] 生成 PNG 和 JSON（数组，包含标签），然后选择该 .json 文件。", "Aseprite アプリが見つかりませんでした。\nAseprite の [ファイル → スプライトシートをエクスポート] で PNG と JSON（配列、タグ付き）を作ってから、その .json ファイルを選んでください。"]),
    ("Aseprite가 파일을 내보내지 못했어요.", ["Aseprite couldn't export the file.", "Aseprite 无法导出文件。", "Aseprite でファイルを書き出せませんでした。"]),
    ("JSON 파일을 읽지 못했어요.", ["Couldn't read the JSON file.", "无法读取 JSON 文件。", "JSON ファイルを読み込めませんでした。"]),
    ("JSON에 프레임이 없어요.", ["The JSON has no frames.", "JSON 中没有帧。", "JSON にフレームがありません。"]),
    ("필요한 태그가 없어요: {}\n\nAseprite 태그 이름을 Walk_Left, Walk_Right, Front_Idle, Fall_Down으로 맞춰 주세요.", ["Missing tags: {}\n\nName your Aseprite tags Walk_Left, Walk_Right, Front_Idle, Fall_Down.", "缺少标签：{}\n\n请将 Aseprite 标签命名为 Walk_Left、Walk_Right、Front_Idle、Fall_Down。", "必要なタグがありません: {}\n\nAseprite のタグ名を Walk_Left, Walk_Right, Front_Idle, Fall_Down にしてください。"]),
    ("시트 그림(PNG)을 읽지 못했어요.", ["Couldn't read the sheet image (PNG).", "无法读取精灵表图片（PNG）。", "シート画像（PNG）を読み込めませんでした。"]),
    ("회전된 시트는 못 읽어요. 내보낼 때 회전을 꺼 주세요.", ["Rotated sheets aren't supported. Turn off rotation when exporting.", "不支持旋转的精灵表，导出时请关闭旋转。", "回転したシートは読み込めません。書き出し時に回転をオフにしてください。"]),
    ("그림이 비어 있어요.", ["The image is empty.", "图片是空的。", "画像が空です。"]),
    ("그림을 저장하지 못했어요.", ["Couldn't save the image.", "无法保存图片。", "画像を保存できませんでした。"]),
    ("JSON의 그림 파일 이름이 이상해요.", ["The image file name in the JSON is invalid.", "JSON 中的图片文件名无效。", "JSON 内の画像ファイル名が正しくありません。"]),
    ("캐릭터 폴더를 만들지 못했어요", ["Couldn't create the character folder", "无法创建角色文件夹", "キャラクターフォルダを作成できませんでした"]),
    ("같은 이름의 PNG 파일이 없어요.", ["There's no PNG file with the same name.", "没有同名的 PNG 文件。", "同じ名前の PNG ファイルがありません。"]),
    ("시트 그림(PNG)을 찾지 못했어요. JSON과 같은 폴더에 두어 주세요.", ["Couldn't find the sheet image (PNG). Put it in the same folder as the JSON.", "未找到精灵表图片（PNG），请放在与 JSON 相同的文件夹中。", "シート画像（PNG）が見つかりません。JSON と同じフォルダに置いてください。"]),
    ("Aseprite 파일을 읽지 못했어요.", ["Couldn't read the Aseprite file.", "无法读取 Aseprite 文件。", "Aseprite ファイルを読み込めませんでした。"]),
    ("Aseprite 파일(.aseprite)이나 시트 JSON(.json)을 골라 주세요.", ["Choose an Aseprite file (.aseprite) or a sheet JSON (.json).", "请选择 Aseprite 文件（.aseprite）或精灵表 JSON（.json）。", "Aseprite ファイル（.aseprite）かシート JSON（.json）を選んでください。"]),
    ("Aseprite 파일이 망가졌거나 읽을 수 없는 형식이에요.", ["The Aseprite file is damaged or in an unsupported format.", "Aseprite 文件已损坏或格式不受支持。", "Aseprite ファイルが壊れているか、対応していない形式です。"]),
    ("Aseprite 파일(.aseprite)이 아니에요.", ["This is not an Aseprite file (.aseprite).", "这不是 Aseprite 文件（.aseprite）。", "Aseprite ファイル（.aseprite）ではありません。"]),
    ("그림이 너무 커요.", ["The image is too large.", "图片太大。", "画像が大きすぎます。"]),
    ("JSON을 읽지 못했어요", ["Couldn't read the JSON", "无法读取 JSON", "JSON を読み込めませんでした"]),
    ("JSON의 칸 크기나 프레임 수가 0이에요.", ["The JSON's cell size or frame count is 0.", "JSON 中的格子尺寸或帧数为 0。", "JSON のセルサイズかフレーム数が 0 です。"]),
    ("'{}' 태그 범위가 이상해요.", ["The '{}' tag range is invalid.", "标签“{}”的范围无效。", "「{}」タグの範囲が正しくありません。"]),
    ("PNG 너비가 JSON과 맞지 않아요.", ["The PNG width doesn't match the JSON.", "PNG 宽度与 JSON 不符。", "PNG の幅が JSON と合いません。"]),
    ("PNG 높이가 JSON보다 작아요.", ["The PNG is shorter than the JSON says.", "PNG 高度小于 JSON 中的值。", "PNG の高さが JSON より小さいです。"]),
    ("PNG를 읽지 못했어요", ["Couldn't read the PNG", "无法读取 PNG", "PNG を読み込めませんでした"]),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookups() {
        assert_eq!(translate("종료", 0), "종료");
        assert_eq!(translate("종료", 1), "Quit");
        assert_eq!(translate("종료", 3), "終了");
        assert_eq!(translate("없는 말", 2), "없는 말");
        assert_eq!(from_code("zh-CN"), 2);
        assert_eq!(from_code("ja-JP"), 3);
        assert_eq!(from_code("fr-FR"), 1);
        for (k, v) in TABLE {
            let holes = k.matches("{}").count();
            assert!(v.iter().all(|s| !s.is_empty() && s.matches("{}").count() == holes), "{k}");
            assert_eq!(TABLE.iter().filter(|(o, _)| o == k).count(), 1, "duplicate {k}");
        }
    }

    #[test]
    fn every_ui_string_has_a_translation() {
        // Every t("…") / tf("…") literal in the sources must be in the table.
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let src = std::fs::read_to_string(entry.path()).unwrap();
            for (i, m) in src.match_indices("t(\"").chain(src.match_indices("tf(\"")) {
                let before = src[..i].chars().last().unwrap_or(' ');
                if before.is_alphanumeric() || before == '_' {
                    continue;
                }
                let rest = &src[i + m.len()..];
                let raw = &rest[..rest.find('"').unwrap_or(0)];
                if raw.chars().any(|c| ('가'..='힣').contains(&c)) {
                    let key = raw.replace("\\n", "\n");
                    assert!(TABLE.iter().any(|(k, _)| *k == key), "missing translation: {raw}");
                }
            }
        }
    }
}
