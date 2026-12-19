// XML serialization (js.md §22): what `XMLSerializer` writes for any node, and
// what `innerHTML`/`outerHTML` read — and `innerHTML` parses — in a document
// that is not an HTML document (markup.js asks). Measured on Firefox 153.0esr
// (js/tests/ns/). Every name is written as stored; a namespace is declared
// where an element or attribute needs one that is not in scope.
(function (g) {
  'use strict';
  var slots = g.__frot_slots;
  var XHTML = 'http://www.w3.org/1999/xhtml', XMLNS = 'http://www.w3.org/2000/xmlns/';
  // The HTML elements written `<br />`; any other empty HTML element keeps
  // its end tag, and an empty element of another namespace is `<a/>`.
  var VOID = ' area base basefont bgsound br col embed frame hr img input keygen link meta param source track wbr ';

  function text(s) {
    return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  }
  function quoted(s) {
    return '"' + text(s).replace(/"/g, '&quot;') + '"';
  }
  function prefixOf(name) {
    return name.indexOf(':') < 0 ? '' : name.slice(0, name.indexOf(':'));
  }
  // The namespaces in scope at the root: no default, and `xml`.
  function scope() {
    return { ':': null, ':xml': 'http://www.w3.org/XML/1998/namespace' };
  }
  function all(ids, inScope) {
    return ids.map(function (id) {
      return node(id, inScope);
    }).join('');
  }
  function element(id, outer) {
    var ns = g.__frot_ns(id), uri = ns[0] || null, local = g.__frot_tag(id);
    var name = (ns[1] ? ns[1] + ':' : '') + local, attrs = g.__frot_attrs(id);
    var inScope = Object.create(outer);
    // The declaration of `prefix` as `to`, unless that is what is in scope.
    function declare(prefix, to) {
      if (inScope[':' + prefix] === to) return '';
      inScope[':' + prefix] = to;
      return ' xmlns' + (prefix ? ':' + prefix : '') + '=' + quoted(to || '');
    }
    // A declaration written as an attribute — parsed, or set by a script —
    // is in scope already.
    attrs.forEach(function (a) {
      if (a[2] === XMLNS) inScope[':' + (a[0] === 'xmlns' ? '' : a[0].slice(6))] = a[1] || null;
    });
    var out = '<' + name + declare(ns[1] || '', uri);
    attrs.forEach(function (a) {
      out += ' ' + a[0] + '=' + quoted(a[1]);
      if (a[2] && a[2] !== XMLNS) out += declare(prefixOf(a[0]), a[2]);
    });
    var html = uri === XHTML;
    var kids = g.__frot_children(html && local === 'template' ? g.__frot_content(id) : id);
    if (kids.length || (html && VOID.indexOf(' ' + local + ' ') < 0)) {
      return out + '>' + all(kids, inScope) + '</' + name + '>';
    }
    return out + (html ? ' />' : '/>');
  }
  function node(id, inScope) {
    var kind = g.__frot_kind(id);
    if (kind === 'element') return element(id, inScope);
    if (kind === 'text') return text(g.__frot_text(id));
    if (kind === 'comment') return '<!--' + g.__frot_text(id) + '-->';
    if (kind !== 'doctype') return all(g.__frot_children(id), inScope);
    var d = g.__frot_doctype(id);
    var ids = d[1] ? ' PUBLIC ' + quoted(d[1]) + (d[2] ? ' ' + quoted(d[2]) : '') : d[2] ? ' SYSTEM ' + quoted(d[2]) : '';
    // In a document, the doctype has a line of its own.
    return '<!DOCTYPE ' + d[0] + ids + '>' + (g.__frot_parent(id) == null ? '' : '\n');
  }

  // markup.js's two questions of a node that is in no HTML document: its
  // markup, or its contents', and its contents parsed from markup. The
  // markup is parsed inside an element declaring `w`'s namespace as the
  // default, and is `w`'s children once it is well-formed.
  function xml(id, inner) {
    return inner ? all(g.__frot_children(id), scope()) : node(id, scope());
  }
  function setInner(w, markup) {
    var doc = g.__frot_parse_xml('<x xmlns=' + quoted(w.namespaceURI || '') + '>' + String(markup) + '</x>');
    if (doc == null) throw g.__frot_domerror('SyntaxError', 'An invalid or illegal string was specified');
    g.__frot_clear(w);
    g.__frot_children(g.__frot_children(doc)[0]).forEach(function (c) {
      w.appendChild(g.__frot_wrap(c));
    });
  }
  [['__frot_xml', xml], ['__frot_xml_set_inner', setInner]].forEach(function (p) {
    Object.defineProperty(g, p[0], { value: p[1], configurable: true });
  });

  var XMLSerializer = g.__frot_iface('XMLSerializer', null, function () {});
  g.__frot_ifaceops(XMLSerializer.prototype, {
    serializeToString: function serializeToString(root) {
      var at = 'XMLSerializer.serializeToString: ';
      if (!arguments.length) throw new TypeError(at + 'At least 1 argument required, but only 0 passed');
      if (!(root instanceof g.Node)) throw new TypeError(at + 'Argument 1 does not implement interface Node.');
      return node(slots(root).id, scope());
    },
  });
})(globalThis);
