import * as vscode from 'vscode';

export function activate(context: vscode.ExtensionContext): void {
    const command = vscode.commands.registerCommand('hzn.preview', () => {
        const editor = vscode.window.activeTextEditor;
        if (!editor || !editor.document.fileName.endsWith('.hzn')) {
            vscode.window.showWarningMessage('Open a .hzn file first.');
            return;
        }
        HznPreviewPanel.createOrShow(context.extensionUri, editor.document);
    });

    const onDidChangeActive = vscode.window.onDidChangeActiveTextEditor(editor => {
        if (editor?.document.fileName.endsWith('.hzn')) {
            HznPreviewPanel.update(editor.document);
        }
    });

    const onDidChange = vscode.workspace.onDidChangeTextDocument(e => {
        if (e.document.fileName.endsWith('.hzn')) {
            HznPreviewPanel.update(e.document);
        }
    });

    context.subscriptions.push(command, onDidChangeActive, onDidChange);
}

export function deactivate(): void {}

class HznPreviewPanel {
    private static current: HznPreviewPanel | undefined;

    private readonly panel: vscode.WebviewPanel;
    private readonly extensionUri: vscode.Uri;
    private readonly disposables: vscode.Disposable[] = [];

    static createOrShow(extensionUri: vscode.Uri, document: vscode.TextDocument): void {
        const column = vscode.window.activeTextEditor
            ? vscode.ViewColumn.Beside
            : vscode.ViewColumn.One;

        if (HznPreviewPanel.current) {
            HznPreviewPanel.current.panel.reveal(column, true);
            HznPreviewPanel.current.sendContent(document.getText(), document.fileName);
            return;
        }

        const panel = vscode.window.createWebviewPanel(
            'hznPreview',
            'HZN Preview',
            { viewColumn: column, preserveFocus: true },
            {
                enableScripts: true,
                retainContextWhenHidden: true,
                localResourceRoots: [vscode.Uri.joinPath(extensionUri, 'media')],
            }
        );

        HznPreviewPanel.current = new HznPreviewPanel(panel, extensionUri);
        HznPreviewPanel.current.sendContent(document.getText(), document.fileName);
    }

    static update(document: vscode.TextDocument): void {
        HznPreviewPanel.current?.sendContent(document.getText(), document.fileName);
    }

    private constructor(panel: vscode.WebviewPanel, extensionUri: vscode.Uri) {
        this.panel = panel;
        this.extensionUri = extensionUri;

        this.panel.webview.html = this.buildHtml();
        this.panel.onDidDispose(() => this.dispose(), null, this.disposables);
    }

    private sendContent(content: string, fileName: string): void {
        const name = fileName.split(/[\\/]/).pop() ?? 'preview';
        this.panel.title = `Preview: ${name}`;
        this.panel.webview.postMessage({ type: 'update', content });
    }

    private buildHtml(): string {
        const webview = this.panel.webview;
        const pkgUri = vscode.Uri.joinPath(this.extensionUri, 'media', 'pkg');
        const jsUri = webview.asWebviewUri(vscode.Uri.joinPath(pkgUri, 'hzn_parser.js'));
        const wasmUri = webview.asWebviewUri(vscode.Uri.joinPath(pkgUri, 'hzn_parser_bg.wasm'));
        const nonce = randomNonce();
        const csp = `default-src 'none'; script-src 'nonce-${nonce}' 'wasm-unsafe-eval' ${webview.cspSource}; style-src 'unsafe-inline'; img-src ${webview.cspSource} data:; connect-src ${webview.cspSource};`;

        return /* html */`<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <meta http-equiv="Content-Security-Policy" content="${csp}">
  <title>HZN Preview</title>
  <style>
    :root {
      --font: var(--vscode-editor-font-family, -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif);
      --mono: var(--vscode-editor-font-family, 'Courier New', monospace);
      --fg: var(--vscode-editor-foreground, #d4d4d4);
      --bg: var(--vscode-editor-background, #1e1e1e);
      --code-bg: var(--vscode-textCodeBlock-background, #2d2d2d);
      --border: var(--vscode-panel-border, #444);
      --accent: var(--vscode-textLink-foreground, #4ec9b0);
    }
    * { box-sizing: border-box; margin: 0; padding: 0; }
    body { font-family: var(--font); color: var(--fg); background: var(--bg); padding: 2rem 3rem; max-width: 900px; line-height: 1.7; }
    h1, h2, h3, h4, h5, h6 { margin: 1.5rem 0 0.5rem; line-height: 1.3; }
    p { margin: 0.75rem 0; }
    code { font-family: var(--mono); background: var(--code-bg); padding: 0.1em 0.35em; border-radius: 3px; font-size: 0.9em; }
    pre { background: var(--code-bg); padding: 1rem; border-radius: 6px; overflow-x: auto; margin: 1rem 0; }
    pre code { background: none; padding: 0; font-size: 0.88em; }
    blockquote { border-left: 4px solid var(--accent); padding-left: 1rem; margin: 1rem 0; opacity: 0.85; }
    hr { border: none; border-top: 1px solid var(--border); margin: 1.5rem 0; }
    ul, ol { padding-left: 1.75rem; margin: 0.5rem 0; }
    li { margin: 0.2rem 0; }
    a { color: var(--accent); }
    strong { font-weight: 700; }
    em { font-style: italic; }
    #status { padding: 1rem; opacity: 0.6; font-style: italic; font-size: 0.9rem; }
    #status.error { color: #f48771; opacity: 1; }
  </style>
</head>
<body>
  <div id="status">Loading WASM renderer\u2026</div>
  <div id="preview" hidden></div>

  <script type="module" nonce="${nonce}">
    import init, { parse_to_html } from '${jsUri}';

    const status  = document.getElementById('status');
    const preview = document.getElementById('preview');

    let wasmReady = false;
    let pending   = null;

    function render(content) {
      try {
        preview.innerHTML = parse_to_html(content);
      } catch (e) {
        preview.innerHTML = '<p style="color:#f48771">Render error: ' + e.message + '</p>';
      }
    }

    window.addEventListener('message', ({ data }) => {
      if (data?.type !== 'update') return;
      if (wasmReady) {
        render(data.content);
      } else {
        pending = data.content;
      }
    });

    try {
      await init('${wasmUri}');
      wasmReady = true;
      status.hidden = true;
      preview.hidden = false;
      if (pending !== null) render(pending);
    } catch (err) {
      status.textContent = 'Failed to load WASM renderer: ' + err.message;
      status.className = 'error';
    }
  </script>
</body>
</html>`;
    }

    private dispose(): void {
        HznPreviewPanel.current = undefined;
        this.panel.dispose();
        this.disposables.forEach(d => d.dispose());
    }
}

function randomNonce(): string {
    const chars = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789';
    return Array.from({ length: 32 }, () => chars[Math.floor(Math.random() * chars.length)]).join('');
}
