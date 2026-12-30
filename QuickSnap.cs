using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows.Forms;

namespace QuickSnap
{
    internal static class Native
    {
        public const int WM_HOTKEY = 0x0312;
        public const int VK_SNAPSHOT = 0x2C;
        public const int HOTKEY_ID = 9001;
        public const int DWMWA_WINDOW_CORNER_PREFERENCE = 33;
        public const int DWMWCP_ROUND = 2;

        [DllImport("user32.dll")]
        public static extern bool SetProcessDPIAware();

        [DllImport("user32.dll")]
        public static extern bool RegisterHotKey(IntPtr hWnd, int id, uint fsModifiers, uint vk);

        [DllImport("user32.dll")]
        public static extern bool UnregisterHotKey(IntPtr hWnd, int id);

        [DllImport("dwmapi.dll")]
        public static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int attrValue, int attrSize);
    }

    internal static class Program
    {
        public static readonly string SaveDir = Path.Combine(Path.GetTempPath(), "Screenshots");

        [STAThread]
        private static void Main()
        {
            bool createdNew;
            using (Mutex mutex = new Mutex(true, "QuickSnap_SingleInstance_Mutex", out createdNew))
            {
                if (!createdNew)
                    return;

                Native.SetProcessDPIAware();
                Application.EnableVisualStyles();
                Application.SetCompatibleTextRenderingDefault(false);
                Application.Run(new TrayAppContext());
            }
        }

        public static void SaveAndCopy(Bitmap bmp, NotifyIcon tray, string label)
        {
            try
            {
                Directory.CreateDirectory(SaveDir);
                string fileName = string.Format("Screenshot_{0:yyyyMMdd_HHmmss_fff}.png", DateTime.Now);
                string fullPath = Path.Combine(SaveDir, fileName);

                bmp.Save(fullPath, ImageFormat.Png);
                Clipboard.SetImage(bmp);

                if (tray != null)
                {
                    tray.ShowBalloonTip(1800, "QuickSnap", label + " (copied & saved to temp)", ToolTipIcon.None);
                }
            }
            catch (Exception ex)
            {
                if (tray != null)
                {
                    tray.ShowBalloonTip(3000, "QuickSnap Error", ex.Message, ToolTipIcon.Error);
                }
            }
        }

        public static Icon CreateAppIcon()
        {
            using (Bitmap bmp = new Bitmap(32, 32))
            using (Graphics g = Graphics.FromImage(bmp))
            {
                g.SmoothingMode = SmoothingMode.AntiAlias;
                g.Clear(Color.Transparent);

                using (SolidBrush bg = new SolidBrush(Color.FromArgb(24, 24, 30)))
                {
                    g.FillEllipse(bg, 1, 1, 30, 30);
                }
                using (Pen pen = new Pen(Color.FromArgb(56, 189, 248), 2.5f))
                {
                    g.DrawLines(pen, new Point[] { new Point(9, 14), new Point(9, 9), new Point(14, 9) });
                    g.DrawLines(pen, new Point[] { new Point(18, 9), new Point(23, 9), new Point(23, 14) });
                    g.DrawLines(pen, new Point[] { new Point(9, 18), new Point(9, 23), new Point(14, 23) });
                    g.DrawLines(pen, new Point[] { new Point(18, 23), new Point(23, 23), new Point(23, 18) });
                }
                using (SolidBrush dot = new SolidBrush(Color.White))
                {
                    g.FillEllipse(dot, 14, 14, 4, 4);
                }

                IntPtr hIcon = bmp.GetHicon();
                return Icon.FromHandle(hIcon);
            }
        }
    }

    internal class HotkeyWindow : NativeWindow, IDisposable
    {
        public event EventHandler HotkeyPressed;
        public bool Registered { get; private set; }

        public HotkeyWindow()
        {
            CreateHandle(new CreateParams());
            Registered = Native.RegisterHotKey(this.Handle, Native.HOTKEY_ID, 0, Native.VK_SNAPSHOT);
        }

        protected override void WndProc(ref Message m)
        {
            if (m.Msg == Native.WM_HOTKEY && m.WParam.ToInt32() == Native.HOTKEY_ID)
            {
                if (HotkeyPressed != null)
                    HotkeyPressed(this, EventArgs.Empty);
            }
            base.WndProc(ref m);
        }

        public void Dispose()
        {
            if (Registered)
            {
                Native.UnregisterHotKey(this.Handle, Native.HOTKEY_ID);
                Registered = false;
            }
            DestroyHandle();
        }
    }

    internal class TrayAppContext : ApplicationContext
    {
        private readonly NotifyIcon _tray;
        private readonly HotkeyWindow _hotkey;
        private readonly Icon _icon;
        private CaptureBarForm _bar;
        private bool _capturing;

        public TrayAppContext()
        {
            _icon = Program.CreateAppIcon();
            _tray = new NotifyIcon();
            _tray.Icon = _icon;
            _tray.Text = "QuickSnap (Press PrtSc to capture)";
            _tray.Visible = true;

            ContextMenuStrip menu = new ContextMenuStrip();
            menu.Items.Add("Chụp toàn màn hình", null, delegate { CaptureFullScreen(); });
            menu.Items.Add("Chụp khu vực", null, delegate { CaptureRegion(); });
            menu.Items.Add("Mở thư mục ảnh tạm", null, delegate { OpenSaveDir(); });
            menu.Items.Add(new ToolStripSeparator());
            menu.Items.Add("Cài đặt phím PrtSc của Windows", null, delegate { OpenKeyboardSettings(); });
            menu.Items.Add("Thoát", null, delegate { ExitApp(); });
            _tray.ContextMenuStrip = menu;

            _tray.DoubleClick += delegate { ShowBar(); };

            _hotkey = new HotkeyWindow();
            _hotkey.HotkeyPressed += delegate { ShowBar(); };

            if (!_hotkey.Registered)
            {
                _tray.ShowBalloonTip(
                    5000,
                    "QuickSnap - Chưa chiếm được phím PrtSc",
                    "Hãy tắt 'Use the Print screen key to open screen capture' trong Settings > Accessibility > Keyboard, rồi khởi động lại QuickSnap.",
                    ToolTipIcon.Warning
                );
            }
        }

        private void ShowBar()
        {
            if (_capturing)
                return;

            if (_bar != null && !_bar.IsDisposed)
            {
                _bar.Activate();
                return;
            }

            _bar = new CaptureBarForm();
            _bar.FullScreenRequested += delegate
            {
                CloseBar();
                CaptureFullScreen();
            };
            _bar.RegionRequested += delegate
            {
                CloseBar();
                CaptureRegion();
            };
            _bar.Show();
            _bar.Activate();
        }

        private void CloseBar()
        {
            if (_bar != null && !_bar.IsDisposed)
            {
                _bar.Hide();
                _bar.Close();
                _bar.Dispose();
                _bar = null;
            }
            Application.DoEvents();
        }

        private void CaptureFullScreen()
        {
            if (_capturing)
                return;
            _capturing = true;

            try
            {
                Thread.Sleep(140);
                Rectangle bounds = Screen.FromPoint(Cursor.Position).Bounds;
                using (Bitmap bmp = new Bitmap(bounds.Width, bounds.Height, PixelFormat.Format32bppArgb))
                {
                    using (Graphics g = Graphics.FromImage(bmp))
                    {
                        g.CopyFromScreen(bounds.Left, bounds.Top, 0, 0, bounds.Size, CopyPixelOperation.SourceCopy);
                    }
                    Program.SaveAndCopy(bmp, _tray, "Đã chụp toàn màn hình");
                }
            }
            finally
            {
                _capturing = false;
            }
        }

        private void CaptureRegion()
        {
            if (_capturing)
                return;
            _capturing = true;

            try
            {
                Thread.Sleep(140);
                Rectangle vBounds = SystemInformation.VirtualScreen;
                Bitmap frozen = new Bitmap(vBounds.Width, vBounds.Height, PixelFormat.Format32bppArgb);
                using (Graphics g = Graphics.FromImage(frozen))
                {
                    g.CopyFromScreen(vBounds.Left, vBounds.Top, 0, 0, vBounds.Size, CopyPixelOperation.SourceCopy);
                }

                using (RegionOverlayForm overlay = new RegionOverlayForm(frozen, vBounds))
                {
                    DialogResult result = overlay.ShowDialog();
                    if (result == DialogResult.OK && overlay.SelectedRegion.Width >= 4 && overlay.SelectedRegion.Height >= 4)
                    {
                        Rectangle r = overlay.SelectedRegion;
                        using (Bitmap cropped = new Bitmap(r.Width, r.Height, PixelFormat.Format32bppArgb))
                        {
                            using (Graphics g = Graphics.FromImage(cropped))
                            {
                                g.DrawImage(frozen, new Rectangle(0, 0, r.Width, r.Height), r, GraphicsUnit.Pixel);
                            }
                            Program.SaveAndCopy(cropped, _tray, "Đã chụp khu vực " + r.Width + "×" + r.Height);
                        }
                    }
                }
                frozen.Dispose();
            }
            finally
            {
                _capturing = false;
            }
        }

        private void OpenSaveDir()
        {
            Directory.CreateDirectory(Program.SaveDir);
            System.Diagnostics.Process.Start("explorer.exe", Program.SaveDir);
        }

        private void OpenKeyboardSettings()
        {
            System.Diagnostics.Process.Start("ms-settings:easeofaccess-keyboard");
        }

        private void ExitApp()
        {
            CloseBar();
            _hotkey.Dispose();
            _tray.Visible = false;
            _tray.Dispose();
            _icon.Dispose();
            ExitThread();
        }
    }

    internal class CaptureBarForm : Form
    {
        public event EventHandler FullScreenRequested;
        public event EventHandler RegionRequested;

        public CaptureBarForm()
        {
            FormBorderStyle = FormBorderStyle.None;
            StartPosition = FormStartPosition.Manual;
            TopMost = true;
            ShowInTaskbar = false;
            KeyPreview = true;
            BackColor = Color.FromArgb(28, 28, 34);
            ForeColor = Color.White;
            Width = 372;
            Height = 56;
            Padding = new Padding(8);

            Rectangle screen = Screen.FromPoint(Cursor.Position).WorkingArea;
            Location = new Point(screen.Left + (screen.Width - Width) / 2, screen.Top + 28);

            Button btnFull = MakeButton("Toàn màn hình", 136, Color.FromArgb(46, 46, 56));
            btnFull.Location = new Point(10, 10);
            btnFull.Click += delegate { if (FullScreenRequested != null) FullScreenRequested(this, EventArgs.Empty); };

            Button btnRegion = MakeButton("Khu vực", 136, Color.FromArgb(2, 132, 199));
            btnRegion.Location = new Point(156, 10);
            btnRegion.Click += delegate { if (RegionRequested != null) RegionRequested(this, EventArgs.Empty); };

            Button btnCancel = MakeButton("✕", 48, Color.FromArgb(52, 52, 62));
            btnCancel.Location = new Point(302, 10);
            btnCancel.Click += delegate { Close(); };

            Controls.Add(btnFull);
            Controls.Add(btnRegion);
            Controls.Add(btnCancel);

            KeyDown += delegate(object s, KeyEventArgs e)
            {
                if (e.KeyCode == Keys.Escape)
                    Close();
                else if (e.KeyCode == Keys.D1 || e.KeyCode == Keys.NumPad1)
                {
                    if (FullScreenRequested != null) FullScreenRequested(this, EventArgs.Empty);
                }
                else if (e.KeyCode == Keys.D2 || e.KeyCode == Keys.NumPad2 || e.KeyCode == Keys.Enter)
                {
                    if (RegionRequested != null) RegionRequested(this, EventArgs.Empty);
                }
            };

            Deactivate += delegate { Close(); };
        }

        protected override void OnHandleCreated(EventArgs e)
        {
            base.OnHandleCreated(e);
            int pref = Native.DWMWCP_ROUND;
            Native.DwmSetWindowAttribute(this.Handle, Native.DWMWA_WINDOW_CORNER_PREFERENCE, ref pref, sizeof(int));
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            base.OnPaint(e);
            using (Pen border = new Pen(Color.FromArgb(72, 72, 86), 1f))
            {
                e.Graphics.DrawRectangle(border, 0, 0, Width - 1, Height - 1);
            }
        }

        private static Button MakeButton(string text, int width, Color bg)
        {
            Button btn = new Button();
            btn.Text = text;
            btn.Width = width;
            btn.Height = 36;
            btn.FlatStyle = FlatStyle.Flat;
            btn.FlatAppearance.BorderSize = 0;
            btn.BackColor = bg;
            btn.ForeColor = Color.White;
            btn.Font = new Font("Segoe UI", 9.5f, FontStyle.Regular);
            btn.Cursor = Cursors.Hand;
            btn.TabStop = false;
            return btn;
        }
    }

    internal class RegionOverlayForm : Form
    {
        private readonly Bitmap _frozen;
        private Point _start;
        private Point _current;
        private bool _dragging;

        public Rectangle SelectedRegion { get; private set; }

        public RegionOverlayForm(Bitmap frozen, Rectangle virtualBounds)
        {
            _frozen = frozen;
            SelectedRegion = Rectangle.Empty;

            FormBorderStyle = FormBorderStyle.None;
            StartPosition = FormStartPosition.Manual;
            Bounds = virtualBounds;
            TopMost = true;
            ShowInTaskbar = false;
            DoubleBuffered = true;
            Cursor = Cursors.Cross;
            KeyPreview = true;

            KeyDown += delegate(object s, KeyEventArgs e)
            {
                if (e.KeyCode == Keys.Escape)
                {
                    DialogResult = DialogResult.Cancel;
                    Close();
                }
            };

            MouseDown += delegate(object s, MouseEventArgs e)
            {
                if (e.Button == MouseButtons.Right)
                {
                    DialogResult = DialogResult.Cancel;
                    Close();
                    return;
                }
                if (e.Button == MouseButtons.Left)
                {
                    _dragging = true;
                    _start = e.Location;
                    _current = e.Location;
                    Invalidate();
                }
            };

            MouseMove += delegate(object s, MouseEventArgs e)
            {
                if (_dragging)
                {
                    _current = e.Location;
                    Invalidate();
                }
            };

            MouseUp += delegate(object s, MouseEventArgs e)
            {
                if (_dragging && e.Button == MouseButtons.Left)
                {
                    _dragging = false;
                    _current = e.Location;
                    Rectangle r = GetRect(_start, _current);
                    if (r.Width >= 4 && r.Height >= 4)
                    {
                        SelectedRegion = r;
                        DialogResult = DialogResult.OK;
                    }
                    else
                    {
                        DialogResult = DialogResult.Cancel;
                    }
                    Close();
                }
            };
        }

        private static Rectangle GetRect(Point a, Point b)
        {
            int x = Math.Min(a.X, b.X);
            int y = Math.Min(a.Y, b.Y);
            int w = Math.Abs(a.X - b.X);
            int h = Math.Abs(a.Y - b.Y);
            return new Rectangle(x, y, w, h);
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            Graphics g = e.Graphics;
            g.DrawImageUnscaled(_frozen, 0, 0);

            using (SolidBrush dim = new SolidBrush(Color.FromArgb(115, 0, 0, 0)))
            {
                if (_dragging)
                {
                    Rectangle r = GetRect(_start, _current);
                    Region outside = new Region(ClientRectangle);
                    outside.Exclude(r);
                    g.FillRegion(dim, outside);
                    outside.Dispose();

                    using (Pen pen = new Pen(Color.FromArgb(56, 189, 248), 2f))
                    {
                        g.DrawRectangle(pen, r);
                    }

                    string sizeText = r.Width + " × " + r.Height;
                    using (Font font = new Font("Segoe UI", 9f, FontStyle.Bold))
                    {
                        SizeF ts = g.MeasureString(sizeText, font);
                        int bx = r.Left;
                        int by = r.Top - (int)ts.Height - 6;
                        if (by < 4) by = r.Bottom + 6;
                        Rectangle badge = new Rectangle(bx, by, (int)ts.Width + 10, (int)ts.Height + 4);
                        using (SolidBrush bg = new SolidBrush(Color.FromArgb(220, 24, 24, 30)))
                        using (SolidBrush fg = new SolidBrush(Color.White))
                        {
                            g.FillRectangle(bg, badge);
                            g.DrawString(sizeText, font, fg, bx + 5, by + 2);
                        }
                    }
                }
                else
                {
                    g.FillRectangle(dim, ClientRectangle);
                }
            }
        }
    }
}
