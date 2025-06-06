import * as path from 'path';
import { workspace, ExtensionContext } from 'vscode';
import {
    LanguageClient,
    LanguageClientOptions,
    ServerOptions,
    Executable
} from 'vscode-languageclient/node';

let client: LanguageClient;

export function activate(context: ExtensionContext) {
    // Path to the LSP executable
    // In production, this would be bundled with the extension
    const command = context.asAbsolutePath(
        path.join('..', 'target', 'release', 'evm-asm-lsp')
    );
    
    const serverOptions: ServerOptions = {
        run: { command } as Executable,
        debug: { command } as Executable,
    };

    const clientOptions: LanguageClientOptions = {
        documentSelector: [{ scheme: 'file', language: 'evm-asm' }],
        synchronize: {
            fileEvents: workspace.createFileSystemWatcher('**/*.eas')
        }
    };

    client = new LanguageClient(
        'evmAsmLsp',
        'EVM Assembly Language Server',
        serverOptions,
        clientOptions
    );

    client.start();
}

export function deactivate(): Thenable<void> | undefined {
    if (!client) {
        return undefined;
    }
    return client.stop();
}