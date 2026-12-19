// XML serialization (js.md §22): what `XMLSerializer` writes for any node, and
// what `innerHTML`/`outerHTML` read — and `innerHTML` parses — in a document
// that is not an HTML document (markup.js asks). Measured on Firefox 153.0esr
// (js/tests/ns/). Every local name is written as stored; a prefix is chosen,
// and declared where it is not in scope, as Gecko's serializer chooses it.
(function (g) {
  'use strict';
  var slots = g.__frot_slots;
  var XHTML = 'http://www.w3.org/1999/xhtml', XMLNS = 'http://www.w3.org/2000/xmlns/';
  var XML = 'http://www.w3.org/XML/1998/namespace';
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
  // The namespaces in scope are a stack of declarations {prefix, uri, owner}
  // — written ones and the ones the serializer adds — and `cx.n` numbers the
  // prefixes it invents, a0, a1…, across one serialization.
  function all(ids, stack, cx) {
    return ids.map(function (id) {
      return node(id, stack, cx);
    }).join('');
  }
  // Gecko's ConfirmPrefix (nsXMLContentSerializer): the prefix a name of
  // namespace `uri` is written with, and whether it needs declaring. A prefix
  // bound to `uri` in scope is used, the name's own first; a prefix bound to
  // another namespace — or a default the element itself declares — gives way
  // to a new one; an attribute in a namespace must have a prefix.
  function confirm(cx, stack, owner, prefix, uri, attr) {
    if (uri === XML) return ['xml', false];
    if (attr && !uri) return ['', false];
    var match = null, seen = false;
    for (var i = stack.length - 1; i >= 0; i--) {
      var d = stack[i];
      if (d.prefix === prefix && !seen && d.uri === uri) {
        match = prefix;
        break;
      }
      if (d.prefix === prefix) {
        seen = true;
        if (prefix || d.owner === owner) return confirm(cx, stack, owner, 'a' + cx.n++, uri, attr);
      }
      if (match === null && d.uri === uri && unshadowed(stack, i)) match = d.prefix;
    }
    if (match !== null && (!attr || match)) return [match, false];
    if (attr && !prefix) return confirm(cx, stack, owner, 'a' + cx.n++, uri, attr);
    return [prefix, !!(prefix || seen || uri)];
  }
  // No declaration nearer than `stack[i]` rebinds its prefix.
  function unshadowed(stack, i) {
    return stack.slice(i + 1).every(function (o) {
      return o.prefix !== stack[i].prefix;
    });
  }
  function declare(stack, owner, prefix, uri) {
    stack.push({ prefix: prefix, uri: uri, owner: owner });
    return ' xmlns' + (prefix ? ':' + prefix : '') + '=' + quoted(uri);
  }
  function element(id, outer, cx) {
    var ns = g.__frot_ns(id), uri = ns[0] || '', local = g.__frot_tag(id), attrs = g.__frot_attrs(id);
    var stack = outer.slice(), skip = -1;
    // Its own declarations are in scope first — a default one on a
    // null-namespace element cannot be written, and is left out.
    attrs.forEach(function (a, i) {
      if (a[2] !== XMLNS && (a[2] || a[0] !== 'xmlns')) return;
      if (a[0] !== 'xmlns') stack.push({ prefix: a[0].slice(6), uri: a[1], owner: id });
      else if (!uri && a[1]) skip = i;
      else stack.push({ prefix: '', uri: a[1], owner: id });
    });
    var tag = confirm(cx, stack, id, ns[1] || '', uri, false), name = (tag[0] ? tag[0] + ':' : '') + local;
    var out = '<' + name + (tag[1] ? declare(stack, id, tag[0], uri) : '');
    attrs.forEach(function (a, i) {
      if (i === skip) return;
      var at = a[2] === XMLNS ? [prefixOf(a[0]), false] : confirm(cx, stack, id, prefixOf(a[0]), a[2] || '', true);
      out += ' ' + (at[0] ? at[0] + ':' : '') + g.__frot_attr_local(a) + '=' + quoted(a[1]);
      if (at[1]) out += declare(stack, id, at[0], a[2]);
    });
    var html = uri === XHTML;
    var kids = g.__frot_children(html && local === 'template' ? g.__frot_content(id) : id);
    if (kids.length || (html && VOID.indexOf(' ' + local + ' ') < 0)) {
      return out + '>' + all(kids, stack, cx) + '</' + name + '>';
    }
    return out + (html ? ' />' : '/>');
  }
  function node(id, stack, cx) {
    var kind = g.__frot_kind(id);
    if (kind === 'element') return element(id, stack, cx);
    if (kind === 'text') return text(g.__frot_text(id));
    if (kind === 'comment') return '<!--' + g.__frot_text(id) + '-->';
    if (kind !== 'doctype') return all(g.__frot_children(id), stack, cx);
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
    return inner ? all(g.__frot_children(id), [], { n: 0 }) : node(id, [], { n: 0 });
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
      return node(slots(root).id, [], { n: 0 });
    },
  });
})(globalThis);
