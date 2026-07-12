use windows::Win32::Foundation::ERROR_CANCELLED;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH,
};
use windows::core::{HRESULT, PCWSTR, w};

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

pub fn pick_data_file() -> Result<Option<String>, String> {
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
            .map_err(|error| error.to_string())?;

        dialog
            .SetTitle(w!("Open data file"))
            .map_err(|error| error.to_string())?;
        dialog
            .SetFileTypes(&DATA_FILTERS)
            .map_err(|error| error.to_string())?;
        dialog
            .SetFileTypeIndex(1)
            .map_err(|error| error.to_string())?;
        let options = dialog.GetOptions().map_err(|error| error.to_string())?;
        dialog
            .SetOptions(options | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM)
            .map_err(|error| error.to_string())?;

        if let Err(error) = dialog.Show(None) {
            let cancelled = HRESULT::from_win32(ERROR_CANCELLED.0);
            return if error.code() == cancelled {
                Ok(None)
            } else {
                Err(error.to_string())
            };
        }

        let item = dialog.GetResult().map_err(|error| error.to_string())?;
        let path = item
            .GetDisplayName(SIGDN_FILESYSPATH)
            .map_err(|error| error.to_string())?;
        let filename = PCWSTR(path.0)
            .to_string()
            .map_err(|error| error.to_string());
        CoTaskMemFree(Some(path.0.cast()));

        filename.map(Some)
    }
}
