#!/usr/bin/env node

const { spawn } = require('child_process');
const readline = require('readline');

// Start the LSP server
const lsp = spawn('./target/release/evm-asm-lsp', [], {
  stdio: ['pipe', 'pipe', 'inherit']
});

// Helper to send JSON-RPC messages
function sendMessage(method, params, id = 1) {
  const message = JSON.stringify({ jsonrpc: '2.0', method, params, id });
  const content = `Content-Length: ${message.length}\r\n\r\n${message}`;
  lsp.stdin.write(content);
}

// Read responses
const rl = readline.createInterface({
  input: lsp.stdout,
  crlfDelay: Infinity
});

let buffer = '';
let contentLength = null;

rl.on('line', (line) => {
  if (line.startsWith('Content-Length: ')) {
    contentLength = parseInt(line.slice(16));
  } else if (line === '' && contentLength) {
    // Empty line means headers are done, next is the content
  }
});

lsp.stdout.on('data', (data) => {
  buffer += data.toString();
  
  while (buffer.includes('\r\n\r\n')) {
    const headerEnd = buffer.indexOf('\r\n\r\n');
    const headers = buffer.slice(0, headerEnd);
    const contentLengthMatch = headers.match(/Content-Length: (\d+)/);
    
    if (contentLengthMatch) {
      const length = parseInt(contentLengthMatch[1]);
      const contentStart = headerEnd + 4;
      
      if (buffer.length >= contentStart + length) {
        const content = buffer.slice(contentStart, contentStart + length);
        console.log('Response:', JSON.parse(content));
        buffer = buffer.slice(contentStart + length);
      } else {
        break;
      }
    }
  }
});

// Send initialization
console.log('Initializing LSP...');
sendMessage('initialize', {
  processId: process.pid,
  rootUri: null,
  capabilities: {}
});

// Wait a bit then send a test document
setTimeout(() => {
  console.log('\nOpening test document...');
  sendMessage('textDocument/didOpen', {
    textDocument: {
      uri: 'file:///test.eas',
      languageId: 'evm-asm',
      version: 1,
      text: `; Test EVM assembly file
push 1
push 2
add
mstore  ; Store result
`
    }
  }, 2);
}, 1000);

// Test hover
setTimeout(() => {
  console.log('\nTesting hover on "mstore"...');
  sendMessage('textDocument/hover', {
    textDocument: { uri: 'file:///test.eas' },
    position: { line: 4, character: 2 } // Position on "mstore"
  }, 3);
}, 2000);

// Graceful shutdown
setTimeout(() => {
  console.log('\nShutting down...');
  sendMessage('shutdown', {}, 4);
  setTimeout(() => process.exit(0), 500);
}, 3000);