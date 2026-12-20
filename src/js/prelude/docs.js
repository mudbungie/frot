// Second documents (js.md §17): DOMParser, Document.parseHTMLUnsafe,
// DOMImplementation, `new Document()` and a document's clone. Each is one more
// parentless document node of this realm's arena (`dom/owner.rs`), as a
// template's contents are; the page is `document`. None has a browsing
// context — `defaultView` and `location` are null, its scripts never run, its
// images never load, no custom element is upgraded in it. What a document is
// beyond its tree — content type, URL, compat mode, ready state — is held
// here, by its wrapper, as Firefox 153.0esr answers it (js/tests/docs/).
(function (g) {
  'use strict';
  var slots = g.__frot_slots;
  var wrap = g.__frot_wrap;
  var brand = g.__frot_brand;
  var iface = g.__frot_iface;
  var D = g.Document;
  var XMLDocument = g.__frot_extends(iface('XMLDocument'), D);
  var HTML = 'text/html', XHTML = 'http://www.w3.org/1999/xhtml';

  function argc(at, need, got) {
    if (got < need)
      throw new TypeError(at + ': At least ' + need + ' argument' + (need > 1 ? 's' : '') +
        ' required, but only ' + got + ' passed');
  }
  // A document's facts. The page's are the window's; a template contents
  // owner document the arena made takes its document's (HTML: same type and
  // URL), and starts uninitialized, as Firefox's does.
  function info(doc) {
    if (doc === g.document) return { type: HTML, url: g.location.href, mode: 'CSS1Compat' };
    var st = slots(doc);
    if (!st.doc) {
      var from = info(wrap(g.__frot_template_source(st.id)));
      made(doc, from.type === HTML ? from.type : 'application/xml', from.url, 'uninitialized');
    }
    return st.doc;
  }
  // Give document wrapper `w` its facts and the interface they imply.
  function made(w, type, url, ready, mode, proto) {
    slots(w).doc = { type: type, url: url, ready: ready, mode: mode || 'CSS1Compat' };
    Object.setPrototypeOf(w, proto || (type === HTML ? g.HTMLDocument : XMLDocument).prototype);
    Object.defineProperty(w, 'location', {
      get: brand(function () {
        return null;
      }, 'get location'),
      enumerable: true,
    });
    return w;
  }
  function parsed(html, dsd, url, ready) {
    var r = g.__frot_parse_html(String(html), dsd);
    return made(wrap(r[0]), HTML, url, ready || 'uninitialized', r[1] ? 'BackCompat' : 'CSS1Compat');
  }
  // An element's qualified name — its prefix and local name as stored —
  // upper-cased only for an XHTML-namespace element of an HTML document
  // (js.md §22).
  function htmlDoc(id) {
    var doc = g.__frot_owner(id);
    return doc === g.__frot_document || info(wrap(doc)).type === HTML;
  }
  function isHtml(id) {
    return g.__frot_ns(id)[0] === XHTML && htmlDoc(id);
  }
  function qname(id) {
    var n = g.__frot_ns(id), q = (n[1] ? n[1] + ':' : '') + g.__frot_tag(id);
    return isHtml(id) ? q.replace(/[a-z]+/g, function (c) { return c.toUpperCase(); }) : q;
  }
  [['__frot_docinfo', info], ['__frot_qname', qname], ['__frot_is_html', isHtml], ['__frot_html_doc', htmlDoc]].forEach(function (p) {
    Object.defineProperty(g, p[0], { value: p[1], configurable: true });
  });

  g.__frot_ifaceattrs(D.prototype, {
    contentType: function () {
      return info(this).type;
    },
    characterSet: function () {
      return 'UTF-8';
    },
  });
  Object.defineProperty(D, 'parseHTMLUnsafe', {
    value: brand(function parseHTMLUnsafe(html) {
      argc('Document.parseHTMLUnsafe', 1, arguments.length);
      return parsed(html, true, 'about:blank');
    }, 'parseHTMLUnsafe'),
    writable: true,
    enumerable: true,
    configurable: true,
  });
  // `new Document()` (dom.js's constructor body answers this): an empty XML
  // document of the plain Document interface.
  Object.defineProperty(g, '__frot_new_document', {
    value: function (target) {
      var w = g.__frot_rebind(Object.create(D.prototype), g.__frot_create_document());
      return made(w, 'application/xml', 'about:blank', 'complete', null, target.prototype);
    },
    configurable: true,
  });
  // `document.cloneNode(deep)`: a new document with the same facts, its
  // children cloned into it when deep.
  Object.defineProperty(g, '__frot_clone_document', {
    value: function (doc, deep) {
      var f = info(doc);
      var w = made(wrap(g.__frot_create_document()), f.type, f.url, 'uninitialized', f.mode,
        Object.getPrototypeOf(doc));
      if (deep)
        Array.prototype.forEach.call(doc.childNodes, function (kid) {
          w.appendChild(w.importNode(kid, true));
        });
      return w;
    },
    configurable: true,
  });

  // --- DOMParser ---------------------------------------------------------------
  var TYPES = [HTML, 'text/xml', 'application/xml', 'application/xhtml+xml', 'image/svg+xml'];
  var DOMParser = iface('DOMParser', null, function () {});
  g.__frot_ifaceops(DOMParser.prototype, {
    // The parsed document has the page's URL; `includeShadowRoots` is not
    // read (Firefox 153.0esr parses a declarative root as a template).
    parseFromString: function parseFromString(str, type) {
      var at = 'DOMParser.parseFromString';
      argc(at, 2, arguments.length);
      type = String(type);
      if (TYPES.indexOf(type) < 0)
        throw new TypeError(at + ": '" + type + "' (value of argument 2) is not a valid value for enumeration SupportedType.");
      return type === HTML ? parsed(str, false, g.location.href) : xml(String(str), type, g.location.href);
    },
  });
  // XML: the declaration is no node. Markup the parser finds not well-formed
  // is Firefox's error document: a lone `parsererror dir=ltr` in its
  // namespace, holding a text then a `sourcetext` element. The text names no
  // cause and no line or column, and `sourcetext` is empty: frot's XML parser
  // reports neither expat's messages nor a position, and a guessed one would
  // be wrong (bl-6103, js.md §22.3).
  var PE = 'http://www.mozilla.org/newlayout/xml/parsererror.xml';
  function xml(src, type, url, strict) {
    var id = g.__frot_parse_xml(src.replace(/^<\?xml[\t\n\r ][^]*?\?>/, ''));
    if (id == null && strict) return null;
    var d = made(wrap(id != null ? id : g.__frot_create_document()), type, url, 'complete', null,
      XMLDocument.prototype);
    if (id == null) {
      var e = d.appendChild(d.createElementNS(PE, 'parsererror'));
      e.setAttribute('dir', 'ltr');
      e.textContent = 'XML Parsing Error: not well-formed\nLocation: ' + url;
      e.appendChild(d.createElementNS(PE, 'sourcetext'));
    }
    return d;
  }

  // A fetched body's document (net.js's XMLHttpRequest): `null` for XML that
  // is not well-formed.
  Object.defineProperty(g, '__frot_make_doc', {
    value: function (text, type, url) {
      return type === HTML ? parsed(text, false, url, 'complete') : xml(String(text), type, url, true);
    },
    configurable: true,
  });

  // --- DOMImplementation: one per document ------------------------------------
  var DOMImplementation = iface('DOMImplementation');
  var NS = { 'http://www.w3.org/1999/xhtml': 'application/xhtml+xml', 'http://www.w3.org/2000/svg': 'image/svg+xml' };
  function fresh(type, proto) {
    return made(wrap(g.__frot_create_document()), type, 'about:blank', 'complete', null, proto);
  }
  g.__frot_ifaceops(DOMImplementation.prototype, {
    hasFeature: function hasFeature() {
      return true;
    },
    createDocumentType: function createDocumentType(name, pub, sys) {
      argc('DOMImplementation.createDocumentType', 3, arguments.length);
      var id = g.__frot_create_doctype(String(name), String(pub), String(sys));
      g.__frot_adopt_node(id, slots(slots(this).doc).id);
      return wrap(id);
    },
    createDocument: function createDocument(ns, qname, doctype) {
      argc('DOMImplementation.createDocument', 2, arguments.length);
      var d = fresh(NS[ns] || 'application/xml', XMLDocument.prototype);
      if (doctype) d.appendChild(doctype);
      if (qname !== null && qname !== '') d.appendChild(d.createElementNS(ns, String(qname)));
      return d;
    },
    createHTMLDocument: function createHTMLDocument() {
      var title = arguments[0];
      var d = fresh(HTML);
      d.appendChild(this.createDocumentType('html', '', ''));
      var html = d.appendChild(d.createElement('html'));
      var head = html.appendChild(d.createElement('head'));
      if (title !== undefined) head.appendChild(d.createElement('title')).textContent = String(title);
      html.appendChild(d.createElement('body'));
      return d;
    },
  });
  g.__frot_ifaceattrs(D.prototype, {
    implementation: function () {
      var st = slots(this);
      if (!st.implementation) {
        st.implementation = Object.create(DOMImplementation.prototype);
        slots(st.implementation).doc = this;
      }
      return st.implementation;
    },
  });
})(globalThis);
