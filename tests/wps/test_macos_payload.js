// Exercise only files inside the packaged profile, including main.js-only hosts.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const {entryScripts, loadScripts} = require('./entry_scripts');
const resources = process.argv[2];

for (const host of ['wps-docs', 'wps-slides']) {
  const directory = path.join(resources, host);
  assert.deepEqual(entryScripts(directory), ['main.js']);
  const trace = [];
  const queue = [];
  const context = vm.createContext({
    console: { log: message => trace.push(message) },
    navigator: { platform: 'MacIntel' },
    setTimeout: callback => queue.push(callback),
    window: {}, wps: {}
  });
  loadScripts(context, directory, ['main.js']);
  assert.equal(context.OnAddinLoad({}), true);
  const ribbon = fs.readFileSync(path.join(directory, 'ribbon.xml'), 'utf8');
  const buttons = [...ribbon.matchAll(/<button\b[^>]*\bid="(\w+)"[^>]*>/g)];
  assert.equal(buttons.length, 4);
  for (const [markup, Id] of buttons) {
    assert.match(markup, /getEnabled="EqnTideEnabled"/);
    assert.equal(context.EqnTideEnabled({Id}), true);
    const image = context.GetImage({Id});
    assert.match(image, /^[a-z]+\.png$/);
    assert.ok(fs.existsSync(path.join(directory, image)));
    if (Id === 'btnBatchConverter') {
      assert.equal(image, 'batch.png');
      const original = path.resolve(__dirname, '../../addins', host, 'assets/icons/file-type-docx-32.png');
      assert.deepEqual(fs.readFileSync(path.join(directory, image)), fs.readFileSync(original));
    }
  }
  let dispatched = 0;
  context.OpenBatchConverter = () => dispatched++;
  queue.length = 0;
  context.OnAction({Id: 'btnBatchConverter'});
  queue.splice(0).forEach(callback => callback());
  assert.equal(dispatched, 1);
  assert.ok(trace.includes('[EqnTide] image btnBatchConverter'));
  assert.ok(trace.includes('[EqnTide] click btnBatchConverter'));
}

const probe = path.join(resources, 'wps-probe');
let alerts = 0;
const context = vm.createContext({alert: () => alerts++});
loadScripts(context, probe, ['main.js']);
assert.equal(context.OnAddinLoad({}), true);
context.OnAction();
assert.equal(alerts, 1);
