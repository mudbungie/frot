// The CSS namespace object (bl-07bb, js.md §21), shaped as Firefox 153.0esr
// measured (js/tests/cssns/): a plain object, not an interface, owning
// supports, escape, registerProperty (non-constructable methods of length 1)
// and the `highlights` getter, tagged 'CSS'. `supports` answers from the
// measured table (css/supports.rs); `escape` is CSSOM's serialize-an-
// identifier, exactly. `registerProperty` checks its definition as Firefox
// does — but an initial value is held to well-formedness only, not to the
// syntax, and a registration never reaches the cascade or getComputedStyle.
// After highlight.js.
(function (g) {
  'use strict';
  var brand = g.__frot_brand;
  var supports = g.__frot_css_supports;
  var registered = new Set();
  var registry;
  var TYPES = 'angle|color|custom-ident|image|integer|length|length-percentage|number|percentage|resolution|string|time|transform-function|url';
  var IDENT = '-?(?:[A-Za-z_\\u0080-\\uffff]|-)[\\w\\u0080-\\uffff-]*';
  var COMPONENT = new RegExp('^(?:<(?:' + TYPES + ')>[+#]?|<transform-list>|(' + IDENT + ')[+#]?)$');
  var RESERVED = /^(?:inherit|initial|unset|revert|revert-layer|revert-rule|default)$/i;
  // A `syntax` descriptor (CSS Properties and Values §5.1), as Firefox reads it.
  function syntaxOk(syntax) {
    return syntax.split('|').every(function (c) {
      var m = COMPONENT.exec(c.trim());
      return m !== null && !(m[1] && RESERVED.test(m[1]));
    });
  }
  function hex(c) {
    return '\\' + c.toString(16) + ' ';
  }
  var where = 'CSS.registerProperty: ';
  // Method definitions: like Gecko's, they refuse `new`. One parameter each,
  // for Firefox's `.length` of 1.
  var CSS = {
    supports(a) {
      if (arguments.length === 0) {
        throw new TypeError('CSS.supports: 0 is not a valid argument count for any overload.');
      }
      return arguments.length === 1 ? supports('' + a) : supports('' + a, '' + arguments[1]);
    },
    escape(v) {
      if (arguments.length === 0) {
        throw new TypeError('CSS.escape: At least 1 argument required, but only 0 passed');
      }
      var s = '' + v;
      var out = '';
      for (var i = 0; i < s.length; i++) {
        var c = s.charCodeAt(i);
        var digit = c >= 0x30 && c <= 0x39;
        if (c === 0) out += '\ufffd';
        else if (c < 0x20 || c === 0x7f || (digit && (i === 0 || (i === 1 && s[0] === '-')))) out += hex(c);
        else if (c === 0x2d && s.length === 1) out += '\\-';
        else if (c >= 0x80 || /[-\w]/.test(s[i])) out += s[i];
        else out += '\\' + s[i];
      }
      return out;
    },
    registerProperty(def) {
      if (arguments.length === 0) {
        throw new TypeError(where + 'At least 1 argument required, but only 0 passed');
      }
      if (def !== undefined && def !== null && typeof def !== 'object' && typeof def !== 'function') {
        throw new TypeError(where + "Argument 1 can't be converted to a dictionary.");
      }
      var d = def || {};
      // A WebIDL dictionary's members are read in name order; both required.
      ['inherits', 'name'].forEach(function (k) {
        if (d[k] === undefined) {
          throw new TypeError(where + "Missing required '" + k + "' member of PropertyDefinition.");
        }
      });
      var name = '' + d.name;
      var syntax = d.syntax === undefined ? '*' : '' + d.syntax;
      var initial = d.initialValue === undefined ? undefined : '' + d.initialValue;
      var universal = syntax.trim() === '*';
      if (name.length < 3 || name.slice(0, 2) !== '--') throw g.__frot_domerror('SyntaxError', where + 'Invalid name');
      if (!universal && !syntaxOk(syntax)) throw g.__frot_domerror('SyntaxError', where + 'Invalid syntax descriptor');
      if (!universal && initial === undefined) {
        throw g.__frot_domerror('SyntaxError', where + 'Initial value is required when syntax is not universal');
      }
      if (initial !== undefined && !supports('--x', initial)) {
        throw g.__frot_domerror('SyntaxError', where + 'Invalid initial value syntax');
      }
      if (registered.has(name)) throw g.__frot_domerror('InvalidModificationError', where + 'Property already registered');
      registered.add(name);
    },
  };
  Object.keys(CSS).forEach(function (k) {
    brand(CSS[k], k);
  });
  Object.defineProperty(CSS, 'highlights', {
    get: brand(function () {
      if (registry === undefined) registry = g.__frot_highlight_registry();
      return registry;
    }, 'get highlights'),
    enumerable: true,
    configurable: true,
  });
  Object.defineProperty(CSS, Symbol.toStringTag, { value: 'CSS', configurable: true });
  Object.defineProperty(g, 'CSS', { value: CSS, writable: true, configurable: true });
})(globalThis);
