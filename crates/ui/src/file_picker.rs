use windows::core::{w, HRESULT, PCWSTR};
use windows::Win32::Foundation::ERROR_CANCELLED;
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_INPROC_SERVER};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FileOpenDialog, IFileOpenDialog, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, SIGDN_FILESYSPATH,
};

// 五组过滤器
const DATA_FILTERS: [COMDLG_FILTERSPEC; 5] = [
    COMDLG_FILTERSPEC {
        pszName: w!("Supported data files"),
        pszSpec: w!("*.csv;*.tsv;*.parquet;*.json;*.jsonl;*.ndjson"),
    },
    COMDLG_FILTERSPEC {
        pszName: w!("CSV and TSV files"),
        pszSpec: w!("*.csv;*.tsv"),
    },
    COMDLG_FILTERSPEC {
        pszName: w!("Parquet files"),
        pszSpec: w!("*.parquet"),
    },
    COMDLG_FILTERSPEC {
        pszName: w!("JSON Lines files"),
        pszSpec: w!("*.json;*.jsonl;*.ndjson"),
    },
    COMDLG_FILTERSPEC {
        pszName: w!("All files"),
        pszSpec: w!("*.*"),
    },
];

/// 利用原生windows文件选择弹框，选择需要打开的文件
/// w!() 宏把 Rust 字符串变成 Windows API 需要的 UTF-16 宽字符串指针
pub fn pick_data_file() -> Result<Option<String>, String> {
    unsafe {
        // 通过com创建windows的IFileOpenDialog实例，CLSCTX_INPROC_SERVER表示在当前进程中加载 COM 实现。
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
            .map_err(|error| error.to_string())?;

        // 标题
        dialog
            .SetTitle(w!("Open data file"))
            .map_err(|error| error.to_string())?;

        // 设置五组文件过滤器，默认第一个
        dialog
            .SetFileTypes(&DATA_FILTERS)
            .map_err(|error| error.to_string())?;
        dialog
            .SetFileTypeIndex(1)
            .map_err(|error| error.to_string())?;

        // 先读取默认选项，再用位追加两项，FOS_FILEMUSTEXIST：只能选择存在的文件，FOS_FORCEFILESYSTEM：获得真实的文件路径
        let options = dialog.GetOptions().map_err(|error| error.to_string())?;
        dialog
            .SetOptions(options | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM)
            .map_err(|error| error.to_string())?;

        // Show(None)会阻塞，直至用户关闭对话框。同时由于windows的关闭也是一种错误，所以需要对取消进行转换Ok(None)
        if let Err(error) = dialog.Show(None) {
            let cancelled = HRESULT::from_win32(ERROR_CANCELLED.0);
            return if error.code() == cancelled {
                Ok(None)
            } else {
                Err(error.to_string())
            };
        }

        // 用户选择文件后的处理
        let item = dialog.GetResult().map_err(|error| error.to_string())?;

        // 上一步得到的是Shell项，使用 SIGDN_FILESYSPATH 使其返回windows path
        let path = item
            .GetDisplayName(SIGDN_FILESYSPATH)
            .map_err(|error| error.to_string())?;

        // PWSTR 不是RUST所分配的字符串，需要从Utf16转换成字符串，同时使用CoTaskMemFree释放原指针内存
        let filename = PCWSTR(path.0)
            .to_string()
            .map_err(|error| error.to_string());
        CoTaskMemFree(Some(path.0.cast()));

        filename.map(Some)
    }
}
