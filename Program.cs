namespace PostFormateo;

internal static class Program
{
    [STAThread]
    private static int Main(string[] args)
    {
        ApplicationConfiguration.Initialize();
        using var instance = new Mutex(true, @"Local\PostFormateo." + System.Security.Principal.WindowsIdentity.GetCurrent().User?.Value, out bool first);
        bool drivers = args.Length == 2 && args[0] == "--drivers";
        if (!first && drivers && WindowsSetup.IsAdmin)
        {
            try { first = instance.WaitOne(TimeSpan.FromSeconds(15)); }
            catch (AbandonedMutexException) { first = true; }
        }
        if (!first)
        {
            MessageBox.Show("Ya hay una ventana abierta en esta sesión.", "LapiFormateo");
            return 1;
        }

        try
        {
            int? driverTab = drivers && int.TryParse(args[1], out int tab) ? tab : null;
            using var window = new DesktopWindow(driverTab);
            Application.Run(window);
        }
        finally { instance.ReleaseMutex(); }
        return 0;
    }
}
