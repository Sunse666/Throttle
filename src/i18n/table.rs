//! The string table: one line per key, English then Chinese.
//!
//! Ordering follows the UI: the menus first, then the windows, then the
//! modules that are not `gui`. Grouping comments mark the sections.
//!
//! Rules for a new entry:
//!  * Both languages on the same line pair, so a reviewer sees them together.
//!  * Placeholders are `{named}`, never `{}`: Chinese reorders sentences.
//!  * `\u{2026}` for the ellipsis, matching the rest of the code base.
//!  * Terms of art stay English: WinDivert, Throttle, PID, GitHub, Windows.

crate::i18n::strings! {
    // -----------------------------------------------------------------
    // Common, reused across windows
    // -----------------------------------------------------------------
    CommonClose        => "Close"                                ; zh: "关闭";
    CommonCancel       => "Cancel"                               ; zh: "取消";
    CommonEdit         => "Edit"                                 ; zh: "编辑";
    CommonDismiss      => "Dismiss"                              ; zh: "忽略";
    CommonApply        => "Apply"                                ; zh: "应用";

    // -----------------------------------------------------------------
    // Menu bar: File
    // -----------------------------------------------------------------
    MenuFile              => "File"                              ; zh: "文件";
    MenuFileImportTheme   => "Import theme\u{2026}"              ; zh: "导入主题\u{2026}";
    MenuFileRules         => "Open rules file"                   ; zh: "打开规则文件";
    MenuFileLog           => "Open log file"                     ; zh: "打开日志文件";
    MenuFileData          => "Open data folder"                  ; zh: "打开数据文件夹";
    MenuFileExit          => "Exit"                              ; zh: "退出";

    // Menu bar: Settings
    MenuSettings          => "Settings"                          ; zh: "设置";
    SetMinimizeToTray     => "Minimise to tray"                  ; zh: "最小化到托盘";
    SetMinimizeToTrayHint => "Minimising hides Throttle to the tray instead of the taskbar." ; zh: "最小化时隐藏到托盘，而不是任务栏。";
    SetCloseToTray        => "Close to tray"                     ; zh: "关闭到托盘";
    SetCloseToTrayHint    => "The X button hides Throttle to the tray. File > Exit still quits." ; zh: "点 X 按钮时隐藏到托盘；文件 > 退出 才会真正关闭。";
    SetStartMinimized     => "Start minimised"                   ; zh: "启动时最小化";
    SetStartMinimizedHint => "Open in the tray instead of a window." ; zh: "启动后直接进入托盘，不显示窗口。";
    SetAutostart          => "Launch at startup"                 ; zh: "开机自动启动";
    SetAutostartHint      => "Start Throttle in the tray when you sign in to Windows." ; zh: "登录 Windows 时在托盘中启动 Throttle。";
    SetTrayUnavailable    => "The system tray is unavailable."   ; zh: "系统托盘不可用。";

    // Menu bar: Themes
    MenuThemes            => "Themes"                            ; zh: "主题";
    ThemesEditor          => "Editor"                            ; zh: "编辑器";
    ThemesDark            => "Dark"                              ; zh: "深色";
    ThemesLight           => "Light"                             ; zh: "浅色";
    ThemesImported        => "Imported"                          ; zh: "已导入";
    ThemesRemove          => "Remove"                            ; zh: "移除";
    ThemesSurprise        => "Surprise me"                       ; zh: "随机一个";
    ThemesCustomise       => "Customise\u{2026}"                 ; zh: "自定义\u{2026}";

    // Menu bar: View
    MenuView              => "View"                              ; zh: "视图";
    ViewColumns           => "Columns"                           ; zh: "列";
    ViewPlot              => "Plot"                              ; zh: "图表";
    ViewAlwaysOnTop       => "Always on top"                     ; zh: "总在最前";
    ViewCompact           => "Compact (hide header plot)"         ; zh: "紧凑模式（隐藏顶部图表）";
    ViewFilterBox         => "Filter box"                        ; zh: "过滤框";
    PlotFill              => "Filled area"                       ; zh: "填充面积";
    PlotLineWidth         => "Line width"                        ; zh: "线宽";
    PlotHistory           => "Header plot history"               ; zh: "顶部图表时间范围";
    PlotResetView         => "Reset view"                        ; zh: "重置视图";

    // Menu bar: Help
    MenuHelp              => "Help"                              ; zh: "帮助";
    MenuHelpDocs          => "Documentation"                     ; zh: "文档";
    MenuHelpIssue         => "Report issue"                      ; zh: "反馈问题";
    MenuHelpUpdate        => "Update available: v{version}\u{2026}" ; zh: "有可用更新：v{version}\u{2026}";
    MenuHelpCheckUpdate   => "Check for updates\u{2026}"          ; zh: "检查更新\u{2026}";
    MenuHelpLicense       => "View license"                      ; zh: "查看许可证";
    MenuHelpNotices       => "Third party notices"               ; zh: "第三方声明";
    MenuHelpCoffee        => "Buy me a coffee"                   ; zh: "请我喝杯咖啡";
    MenuHelpAbout         => "About Throttle"                    ; zh: "关于 Throttle";

    // -----------------------------------------------------------------
    // Process table and detail panel
    // -----------------------------------------------------------------
    ColProcess            => "Process"                           ; zh: "进程";
    // The two synthetic rows. The keys behind them stay "<unknown>" and
    // "system": they are what rules.json stores and what the backend compares.
    RowUnknown            => "Unknown"                           ; zh: "未知";
    RowSystem             => "System"                            ; zh: "系统";
    ColFlows              => "Flows"                             ; zh: "连接数";
    ColDown               => "Down"                              ; zh: "下载";
    ColUp                 => "Up"                                ; zh: "上传";
    ColTotalDown          => "Total down"                        ; zh: "累计下载";
    ColTotalUp            => "Total up"                          ; zh: "累计上传";
    ColRule               => "Rule"                              ; zh: "规则";
    FilterPlaceholder     => "Filter processes (Ctrl+F)"         ; zh: "筛选进程（Ctrl+F）";
    FilterClear           => "Clear"                             ; zh: "清除";
    FilterActive          => "Active"                            ; zh: "活跃";
    FilterActiveHint      => "Only processes moving data right now" ; zh: "只显示当前有流量的进程";
    FilterCount           => "{shown} of {total}"                ; zh: "{shown} / {total}";
    DetailEmpty           => "Select a process to see details"   ; zh: "选择一个进程查看详情";
    DetailPid             => "PID"                               ; zh: "PID";
    DetailFlows           => "Flows"                             ; zh: "连接数";
    DetailDownload        => "Download"                          ; zh: "下载";
    DetailUpload          => "Upload"                            ; zh: "上传";
    DetailTotalDown       => "Total down"                        ; zh: "累计下载";
    DetailTotalUp         => "Total up"                          ; zh: "累计上传";
    DetailRule            => "Rule"                              ; zh: "规则";
    DetailHistory         => "History (per second)"              ; zh: "历史速率（每秒）";
    DetailPlotResetHint   => "Double click the plot to reset the view" ; zh: "双击图表可重置视图";
    DetailPlotUsageHint   => "Scroll to zoom the time axis, drag to pan, double click to reset, right click for options" ; zh: "滚轮缩放时间轴，拖动平移，双击重置，右键更多选项";
    OpenFolder            => "Open {folder}"                     ; zh: "打开 {folder}";

    // Rate and total columns
    TotalDown             => "Down {rate}"                       ; zh: "下载 {rate}";
    TotalUp               => "Up {rate}"                         ; zh: "上传 {rate}";
    ProcessCount          => "{count} processes"                 ; zh: "{count} 个进程";
    RateDownShort         => "Dn {rate}"                         ; zh: "下 {rate}";
    RateUpShort           => "Up {rate}"                         ; zh: "上 {rate}";
    RuleBlocked           => "BLOCKED"                           ; zh: "已封禁";
    RuleOff               => "Off: {summary}"                    ; zh: "已停用：{summary}";

    // -----------------------------------------------------------------
    // Right-click menu on a process
    // -----------------------------------------------------------------
    CtxUnattributed       => "Unattributed traffic cannot be limited" ; zh: "无法归因的流量不能限速";
    CtxSystemWarning      => "Kernel traffic: includes VPN tunnels, network shares and Windows Update" ; zh: "内核流量：包含 VPN 隧道、网络共享与 Windows 更新";
    CtxSetDownLimit       => "Set download limit\u{2026}"         ; zh: "设置下载限速\u{2026}";
    CtxSetUpLimit         => "Set upload limit\u{2026}"           ; zh: "设置上传限速\u{2026}";
    CtxBlock              => "Block"                             ; zh: "封禁";
    CtxUnblock            => "Unblock"                           ; zh: "解除封禁";
    CtxWhenFinished       => "When transfer finishes\u{2026}"     ; zh: "传输完成后\u{2026}";
    CtxEditPower          => "Edit power action\u{2026}"          ; zh: "编辑电源动作\u{2026}";
    CtxCancelPower        => "Cancel power action"               ; zh: "取消电源动作";
    CtxDisableRule        => "Disable rule"                      ; zh: "停用规则";
    CtxEnableRule         => "Enable rule"                       ; zh: "启用规则";
    CtxRemoveRule         => "Remove rule"                       ; zh: "移除规则";

    // -----------------------------------------------------------------
    // Set limit dialog
    // -----------------------------------------------------------------
    LimitTitle            => "Set {dir} limit"                   ; zh: "设置{dir}上限";
    LimitDirDownload      => "download"                          ; zh: "下载";
    LimitDirUpload        => "upload"                            ; zh: "上传";
    LimitProcess          => "Process: {name}"                   ; zh: "进程：{name}";
    LimitHint             => "Leave empty for unlimited."        ; zh: "留空表示不限速。";
    LimitPlaceholder      => "e.g. 2"                            ; zh: "例如 2";
    LimitBadNumber        => "Enter a plain number, e.g. 2 or 0.5" ; zh: "请输入一个数字，例如 2 或 0.5";

    // -----------------------------------------------------------------
    // When-transfer-finishes dialog and its banner
    // -----------------------------------------------------------------
    FinishTitle           => "When transfer finishes"            ; zh: "传输完成后";
    FinishStart           => "Start"                             ; zh: "开始";
    FinishProcess         => "Process: {name}"                   ; zh: "进程：{name}";
    FinishExperimental    => "Experimental"                      ; zh: "实验性";
    FinishExperimentalHint=> "New and lightly tested. A long connection outage can look like a finished transfer." ; zh: "新功能，测试有限。长时间断网看起来和传输完成一样。";
    FinishAction          => "Action"                            ; zh: "电源动作";
    FinishWatch           => "Watch"                             ; zh: "监视方向";
    FinishWatchUploadHint=> "Upload never goes quiet for a client that keeps seeding, so the action would never run." ; zh: "对持续做种的客户端，上传永远不会安静下来，这个动作将一直不触发。";
    FinishThreshold       => "Finished when it stays below"      ; zh: "低于此速率视为完成";
    FinishFor             => "for"                               ; zh: "持续";
    FinishMinute          => "minute"                            ; zh: "分钟";
    FinishMinutes         => "minutes"                           ; zh: "分钟";
    FinishForce           => "Force apps to close"               ; zh: "强制关闭应用";
    FinishForceHint       => "Without this, an app with unsaved work can hold the shutdown up. With it, that work is lost." ; zh: "不勾选时，有未保存内容的应用可能让关机卡住；勾选后这些内容会丢失。";
    FinishHowItWorks      => "Watching starts once the process has stayed above that rate for {secs} seconds. The bar at the top shows the time left and a Cancel button, and Throttle comes back on screen near the end." ; zh: "进程持续高于该速率 {secs} 秒后才开始监视。顶部横幅显示剩余时间和「取消」按钮，临近结束时 Throttle 会回到前台。";
    FinishReplaces        => "Replaces the watch on {name}."     ; zh: "将替换对 {name} 的监视。";
    FinishThresholdError  => "Enter a rate above zero, e.g. 100" ; zh: "请输入大于 0 的速率，例如 100";
    FinishFailed          => "Power action failed: {error}"      ; zh: "电源动作失败：{error}";
    FinishBanner          => "{name} finishes {gerund}: {action} in {time}" ; zh: "{name} {gerund}完成，{action}倒计时 {time}";
    FinishBannerDetail    => "(below {rate} for {minutes} min)"  ; zh: "（低于 {rate} 持续 {minutes} 分钟）";

    // -----------------------------------------------------------------
    // Appearance (Customise window)
    // -----------------------------------------------------------------
    CsTitle               => "Customise"                         ; zh: "自定义";
    CsCorners             => "Corners"                           ; zh: "圆角";
    CsCornersHint         => "How rounded buttons, menus and windows are." ; zh: "按钮、菜单和窗口的圆角程度。";
    CsCornerNone          => "Square"                            ; zh: "直角";
    CsCornerSubtle        => "Subtle"                            ; zh: "轻微";
    CsCornerRound         => "Round"                             ; zh: "圆角";
    CsCornerPill          => "Pill"                              ; zh: "全圆";
    CsDensity             => "Density"                           ; zh: "密度";
    CsDensityHint         => "Spacing between widgets and the height of table rows." ; zh: "控件间距与表格行高。";
    CsDensityCompact      => "Compact"                          ; zh: "紧凑";
    CsDensityNormal       => "Normal"                            ; zh: "标准";
    CsDensitySpacious     => "Spacious"                          ; zh: "宽松";
    CsScale               => "Scale"                             ; zh: "缩放";
    CsScaleHint           => "Size of everything in the window."  ; zh: "窗口内所有元素的大小。";
    CsScaleHint2          => "Ctrl + and Ctrl - also zoom; the setting is remembered." ; zh: "也可用 Ctrl + / Ctrl - 缩放，设置会被记住。";
    CsFont                => "Font"                              ; zh: "字体";
    CsFontHint            => "The typeface used for the whole window." ; zh: "整个窗口使用的字体。";
    CsFontDefault         => "Default"                           ; zh: "默认";
    CsFontMonospace       => "Monospace"                         ; zh: "等宽";
    CsLanguage            => "Language"                          ; zh: "语言";
    CsLanguageHint        => "The language of the interface. Takes effect at once." ; zh: "界面语言，选择后立即生效。";
    CsLanguageSystem      => "(follows Windows)"                 ; zh: "（跟随系统）";
    CsDetails             => "Details"                           ; zh: "细节";
    CsShadows             => "Shadows"                           ; zh: "阴影";
    CsShadowsHint         => "Drop shadows under menus, popups and windows." ; zh: "菜单、弹出层和窗口的投影。";
    CsStripes             => "Table stripes"                     ; zh: "表格斑马纹";
    CsStripesHint         => "Shade every other row of the process table." ; zh: "进程表隔行变色。";
    CsButtonFrames        => "Button frames"                     ; zh: "按钮边框";
    CsButtonFramesHint    => "Draw a frame around buttons; off shows flat text buttons." ; zh: "给按钮画边框；关闭后是扁平文字按钮。";
    CsMonoNumbers         => "Monospace numbers"                 ; zh: "等宽数字";
    CsMonoNumbersHint     => "Line up the rate and total columns in a fixed width font." ; zh: "速率和累计列使用等宽字体对齐。";
    CsAccents             => "Accents"                           ; zh: "强调色";
    CsCustomAccents       => "Custom accents"                    ; zh: "自定义强调色";
    CsCustomAccentsHint   => "Pick your own download, upload and blocked colours." ; zh: "自选下载、上传和封禁的颜色。";
    CsAccentDownload      => "Download"                          ; zh: "下载";
    CsAccentUpload        => "Upload"                            ; zh: "上传";
    CsAccentBlocked       => "Blocked"                           ; zh: "封禁";
    CsReset               => "Reset to defaults"                 ; zh: "恢复默认";
    CsResetHint           => "Go back to the stock look."        ; zh: "回到默认外观。";

    // -----------------------------------------------------------------
    // Finish watch: directions, actions, status
    // -----------------------------------------------------------------
    TrDownload            => "Download"                          ; zh: "下载";
    TrUpload              => "Upload"                            ; zh: "上传";
    TrBoth                => "Download and upload"               ; zh: "下载和上传";
    NounDownload          => "download"                          ; zh: "下载";
    NounUpload            => "upload"                            ; zh: "上传";
    NounTransfer          => "transfer"                          ; zh: "传输";
    GerundDownload        => "downloading"                       ; zh: "下载";
    GerundUpload          => "uploading"                         ; zh: "上传";
    GerundTransfer        => "transferring"                      ; zh: "传输";
    ActShutdown           => "Shut down"                         ; zh: "关机";
    ActSleep              => "Sleep"                             ; zh: "睡眠";
    ActHibernate          => "Hibernate"                         ; zh: "休眠";
    ActShutdownProg       => "Shutting down"                     ; zh: "正在关机";
    ActSleepProg          => "Going to sleep"                    ; zh: "正在睡眠";
    ActHibernateProg      => "Hibernating"                       ; zh: "正在休眠";
    StatusWaiting         => "waiting for the {noun} to start"   ; zh: "等待{noun}开始";
    // The banner reads "{name} downloading finishes", so the gerund is bare
    // there; standing alone as a status it needs its own phrasing.
    StatusDownloading     => "downloading"                       ; zh: "正在下载";
    StatusUploading       => "uploading"                         ; zh: "正在上传";
    StatusTransferring    => "transferring"                      ; zh: "正在传输";
    StatusQuiet           => "quiet, {action} in {time}"         ; zh: "已安静，{action}倒计时 {time}";

    // -----------------------------------------------------------------
    // Tray
    // -----------------------------------------------------------------
    TrayShow              => "Show Throttle"                     ; zh: "显示 Throttle";
    TrayExit              => "Exit"                              ; zh: "退出";
    TrayMoreRules         => "{count} more in the window"        ; zh: "还有 {count} 条在主窗口";
    TrayRuleLabel         => "{name}: {summary}"                 ; zh: "{name}：{summary}";
    TrayTooltip           => "Throttle\nDown {down}\nUp {up}"    ; zh: "Throttle\n下载 {down}\n上传 {up}";

    // -----------------------------------------------------------------
    // Bundled theme names (the palette names themselves stay as they are)
    // -----------------------------------------------------------------
    ThemeSystem           => "Default (follow system)"           ; zh: "默认（跟随系统）";
    ThemeLight            => "Light"                             ; zh: "浅色";
    ThemeDark             => "Dark"                              ; zh: "深色";

    // -----------------------------------------------------------------
    // Updates
    // -----------------------------------------------------------------
    UpdateAvailable       => "Throttle v{version} is available (you have v{current})." ; zh: "Throttle v{version} 已发布（当前 v{current}）。";
    UpdateDownloading     => "Downloading update\u{2026}"         ; zh: "正在下载更新\u{2026}";
    UpdateFailed          => "Update failed: {error}"            ; zh: "更新失败：{error}";
    UpdateInstall         => "Update and restart"                ; zh: "更新并重启";
    UpdateNotes           => "Release notes"                     ; zh: "发行说明";
    UpdateDownload        => "Download"                          ; zh: "下载";
    UpdateSpawnError      => "could not start the new version: {error}" ; zh: "无法启动新版本：{error}";
    UpdateAutostartError  => "Could not update the startup task: {error}" ; zh: "无法更新开机启动任务：{error}";

    // -----------------------------------------------------------------
    // About
    // -----------------------------------------------------------------
    AboutTitle            => "About Throttle"                    ; zh: "关于 Throttle";
    AboutVersion          => "Version {version}"                 ; zh: "版本 {version}";
    AboutDriver           => "Packet driver"                     ; zh: "抓包驱动";
    AboutDriverVersion    => "WinDivert {version}"               ; zh: "WinDivert {version}";
    AboutToolkit          => "UI toolkit"                        ; zh: "界面框架";
    AboutLicense          => "License"                           ; zh: "许可证";
    AboutDataFolder       => "Data folder"                       ; zh: "数据文件夹";
    AboutCopyright        => "Copyright \u{a9} 2026 Francesco Gruosso" ; zh: "版权所有 \u{a9} 2026 Francesco Gruosso";

    // -----------------------------------------------------------------
    // Import failure and the backend error window
    // -----------------------------------------------------------------
    ImportFailedTitle     => "Import failed"                     ; zh: "导入失败";
    ImportFailedBody      => "The colour theme could not be imported." ; zh: "无法导入该配色主题。";
    ErrorTitle            => "Throttle could not start"          ; zh: "Throttle 无法启动";
    ErrorBody             => "Throttle could not open WinDivert, the network driver it uses to measure and limit traffic. The details below say why." ; zh: "Throttle 无法打开 WinDivert——用于统计和限速的抓包驱动。下方详细说明原因。";
    ErrorDetails          => "Details:"                          ; zh: "详细情况：";
    ErrorCopy             => "Copy details"                      ; zh: "复制详情";

    // -----------------------------------------------------------------
    // Driver failure report (backend::diagnose)
    // -----------------------------------------------------------------
    DiagBlockedDriver     => "Windows blocked {driver} from loading. Security software or a driver policy on this computer does not allow it, or this is a virtual machine that cannot load drivers. Check your antivirus history for WinDivert. On a work or managed computer, ask your IT team to allow the driver." ; zh: "Windows 阻止了 {driver} 加载。可能是本机的安全软件或驱动策略不允许，也可能是无法加载驱动的虚拟机。请查看杀毒软件的历史记录里有没有 WinDivert。如果在公司或受管理的电脑上，请让 IT 部门放行该驱动。";
    DiagOpenFailed        => "Could not open the WinDivert driver: {error}." ; zh: "无法打开 WinDivert 驱动：{error}。";
    DiagAccessDeniedElevated => "Windows denied access to the WinDivert driver even though Throttle is running as Administrator. On a work or managed computer this usually means security software or a driver policy is blocking {driver}. Check your antivirus history for a blocked or quarantined file, and ask your IT team to allow the driver." ; zh: "尽管 Throttle 已以管理员身份运行，Windows 仍拒绝访问 WinDivert 驱动。在公司或受管理的电脑上，这通常意味着安全软件或驱动策略拦截了 {driver}。请查看杀毒软件历史里是否有被拦截或隔离的文件，并让 IT 部门放行该驱动。";
    DiagNotElevated       => "Throttle is not running as Administrator. Right click throttle.exe and choose \"Run as administrator\"." ; zh: "Throttle 没有以管理员身份运行。右键点击 throttle.exe，选择「以管理员身份运行」。";
    DiagStaleRegistration => "Windows already has a WinDivert driver registered, and it points at a file that no longer exists: {path}. An earlier start of Throttle from another folder (for example straight from inside the zip), or another program that uses WinDivert, left it behind. Open a Command Prompt as administrator, run \"sc delete WinDivert\", then start Throttle again." ; zh: "Windows 里已注册过一个 WinDivert 驱动，但它指向的文件已不存在：{path}。这可能是之前在别的文件夹里启动过 Throttle（比如直接在压缩包里运行），也可能是别的使用 WinDivert 的程序留下的。请以管理员身份打开命令提示符，执行 \"sc delete WinDivert\"，然后重新启动 Throttle。";
    DiagDriverPresent     => "{driver} is next to throttle.exe, but Windows could not start the driver. The usual cause is security software blocking the driver or removing its registration. Bitdefender is known to do this, and its folder exceptions do not prevent it. Check your antivirus history for WinDivert. Also make sure the Throttle folder is on a local disk (not a network drive or a cloud synced folder), then restart Windows and try again." ; zh: "{driver} 就在 throttle.exe 旁边，但 Windows 无法启动该驱动。常见原因是安全软件拦截了驱动或删除了它的注册项，已知 Bitdefender 会这样做，而且把文件夹加入例外也无法避免。请查看杀毒软件历史里有没有 WinDivert。另外请确认 Throttle 所在文件夹在本地磁盘上（不是网络驱动器或云同步文件夹），然后重启 Windows 再试。";
    DiagDriverMissing     => "{driver} was not found next to throttle.exe. Extract the whole zip into one folder. If the file disappears again, your antivirus is removing it." ; zh: "在 throttle.exe 旁边找不到 {driver}。请把整个压缩包完整解压到一个文件夹。如果文件再次消失，那是杀毒软件把它删掉了。";
    DiagBadSignature      => "Windows rejected the digital signature of {driver}. Download Throttle again in case the file is damaged. A driver signing policy on this computer can also cause this." ; zh: "Windows 拒绝了 {driver} 的数字签名。文件可能已损坏，请重新下载 Throttle。本机的驱动签名策略也可能导致这个问题。";
    DiagVersionConflict   => "Another program has already loaded a different version of the WinDivert driver. Close that program or restart Windows, then try again." ; zh: "另一个程序已经加载了不同版本的 WinDivert 驱动。请关闭该程序或重启 Windows 后再试。";
    DiagBfeDisabled       => "The Windows service \"Base Filtering Engine\" is disabled. Throttle needs it: enable and start it in services.msc, then try again." ; zh: "Windows 服务「基础筛选引擎」（Base Filtering Engine）已被禁用，而 Throttle 需要它。请在 services.msc 中启用并启动该服务，然后重试。";
    DiagFieldError        => "WinDivert error: {error}"          ; zh: "WinDivert 错误：{error}";
    DiagFieldElevated     => "Running as Administrator: {value}" ; zh: "以管理员身份运行：{value}";
    DiagFieldDriverFile   => "{file}: {value}"                   ; zh: "{file}：{value}";
    DiagFieldFolder       => "Folder: {value}"                   ; zh: "所在文件夹：{value}";
    DiagFieldRegistered   => "Registered driver: {value}"        ; zh: "已注册的驱动：{value}";
    DiagYes               => "yes"                               ; zh: "是";
    DiagNo                => "no"                                ; zh: "否";
    DiagUnknown           => "unknown"                           ; zh: "未知";
    DiagFound             => "found"                             ; zh: "存在";
    DiagMissing           => "missing"                           ; zh: "缺失";
    DiagNone              => "none"                              ; zh: "无";
}
