// The members of Document (bl-9f79, identity.md §3.21). `document` is the
// wrapper of the arena's document node — `HTMLDocument.prototype <-
// Document.prototype <- Node.prototype <- EventTarget.prototype`, as on the
// binary — so the tree operations and attributes are Node's, the ParentNode
// members come from elem2.js's mixin, and this file holds what is Document's
// own: creation, the document-level collections, and the probe surface
// jQuery's feature detection reads (readyState, compatMode,
// implementation.createHTMLDocument). The instance owns `location` alone
// (envobj.js). Loads after elem2.js.
(function (g) {
  'use strict';
  var wrap = g.__frot_wrap;
  var slots = g.__frot_slots;
  var P = g.Document.prototype;

  // What importNode and adoptNode refuse before they move anything.
  function foreign(op, argc, node) {
    var at = 'Document.' + op + ': ';
    if (!argc) throw new TypeError(at + 'At least 1 argument required, but only 0 passed');
    if (!(node instanceof g.Node)) throw new TypeError(at + 'Argument 1 does not implement interface Node.');
    if (node.nodeType === 9) throw g.__frot_domerror('NotSupportedError', 'Operation is not supported');
  }

  function query(doc, sel) {
    return g.__frot_query(slots(doc).id, sel);
  }
  // DOM's "validate and extract" as Firefox 153.0esr does it (js/tests/ns/):
  // [namespace, prefix, local name] of a qualified name, or its DOMException.
  // An attribute's local name may be anything without a space, `/`, `=` or `>`.
  var XHTML = 'http://www.w3.org/1999/xhtml';
  var ATTR = /^[^\t\n\f\r \0\/=>]+$/;
  var XML = 'http://www.w3.org/XML/1998/namespace', XMLNS = 'http://www.w3.org/2000/xmlns/';
  function qualify(ns, qname, attr) {
    ns = ns === null || ns === undefined || ns === '' ? null : String(ns);
    qname = String(qname);
    var at = qname.indexOf(':'), prefix = at < 0 ? null : qname.slice(0, at), local = qname.slice(at + 1);
    var name = attr ? ATTR
      : /^[A-Za-z][^\t\n\f\r \0\/>]*$|^[:_\u0080-\uffff][\w.:\u0080-\uffff-]*$/;
    if (!name.test(local) ||
      !/^[^\t\n\f\r \0\/>]+$/.test(prefix === null ? 'a' : prefix)) {
      throw g.__frot_domerror('InvalidCharacterError', 'String contains an invalid character');
    }
    if ((prefix !== null && ns === null) || (prefix === 'xml' && ns !== XML) ||
      (prefix === 'xmlns' || qname === 'xmlns') !== (ns === XMLNS)) {
      throw g.__frot_domerror('NamespaceError', 'An attempt was made to create or change an object in a way '
        + 'which is incorrect with regard to namespaces');
    }
    return [ns, prefix, local];
  }
  Object.defineProperty(g, '__frot_qualify', { value: qualify, configurable: true });
  // The one attribute-name rule of the name-taking methods (createAttribute,
  // setAttribute, toggleAttribute): Firefox's error names the method.
  function attrName(name, method) {
    name = String(name);
    if (!ATTR.test(name)) throw g.__frot_domerror('InvalidCharacterError', method + ': Invalid attribute name');
    return name;
  }
  Object.defineProperty(g, '__frot_attr_name', { value: attrName, configurable: true });

  // A node made by `doc` is `doc`'s (js.md §17): the arena makes it the
  // page's, and a second document adopts it.
  function made(doc, id) {
    if (doc !== g.document) g.__frot_adopt_node(id, slots(doc).id);
    return wrap(id);
  }

  g.__frot_ifaceops(P, {
    // The document decides the name's case and namespace (js.md §22): an HTML
    // document lower-cases; it and an XHTML one make XHTML elements.
    createElement: function createElement(tag) {
      var type = g.__frot_docinfo(this).type, html = type === 'text/html', name = String(tag);
      if (html) name = name.replace(/[A-Z]+/g, function (c) { return c.toLowerCase(); });
      return made(this, g.__frot_create_element(html || type === 'application/xhtml+xml' ? XHTML : null, null, name));
    },
    // Namespaced creation: the name is validated and stored as given.
    createElementNS: function createElementNS(ns, qname) {
      if (arguments.length < 2) {
        throw new TypeError('Document.createElementNS: At least 2 arguments required, but only '
          + arguments.length + ' passed');
      }
      return made(this, g.__frot_create_element.apply(null, qualify(ns, qname)));
    },
    // A fragment is an arena node (bl-de06): a parentless holder whose
    // children the arena moves when it is inserted.
    createDocumentFragment: function createDocumentFragment() {
      return made(this, g.__frot_create_fragment());
    },
    createTextNode: function createTextNode(text) {
      return made(this, g.__frot_create_text(String(text)));
    },
    // A real arena comment (bl-79db): frameworks insert comments as anchors and
    // navigate from them (parentNode/nextSibling) to place later content.
    createComment: function createComment(text) {
      return made(this, g.__frot_create_comment(String(text)));
    },
    // Importing is cloning into this document, adopting is removing and
    // moving into it (js.md §17). Another window's node is copied in (import)
    // or moved in (adopt) by adopt.js. The refusals are Firefox 153.0esr's
    // (js.md §15).
    importNode: function importNode(node) {
      var copy = g.__frot_own(node, true, !!arguments[1]);
      if (copy !== node) return copy;
      foreign('importNode', arguments.length, node);
      copy = node.cloneNode(!!arguments[1]);
      g.__frot_adopt_node(slots(copy).id, slots(this).id);
      return copy;
    },
    adoptNode: function adoptNode(node) {
      node = g.__frot_own(node);
      foreign('adoptNode', arguments.length, node);
      g.__frot_detach(slots(node).id);
      g.__frot_adopt_node(slots(node).id, slots(this).id);
      return node;
    },
    // An uninitialized event of the named interface (event.js's table).
    createEvent: function createEvent(name) {
      if (!arguments.length)
        throw new TypeError('Document.createEvent: At least 1 argument required, but only 0 passed');
      return g.__frot_create_event(name);
    },
    getElementsByName: function getElementsByName(name) {
      g.__frot_argc(this, arguments, 1, 'getElementsByName');
      return g.__frot_nodelist(g.__frot_by_name(slots(this).id, String(name)));
    },
  });

  function child(doc, kind) {
    var kids = g.__frot_children(slots(doc).id).filter(function (id) {
      return g.__frot_kind(id) === kind;
    });
    return wrap(kids[0]);
  }
  g.__frot_ifaceattrs(P, {
    compatMode: function () {
      return g.__frot_docinfo(this).mode;
    },
    // The document's one doctype and one element child (the tree holds at
    // most one of each).
    doctype: function () {
      return child(this, 'doctype');
    },
    documentElement: function () {
      return child(this, 'element');
    },
    // The page's is advanced by the host lifecycle (loop.js) through the
    // slot; a second document's is what it was made with.
    readyState: function () {
      return this === g.document ? slots(this).readyState || 'loading' : g.__frot_docinfo(this).ready;
    },
    head: function () {
      return this.querySelector('head');
    },
    // document.scripts (bl-c296): AWS WAF's challenge walks it looking for its
    // own integration script. On Firefox 153.0esr it is an HTMLCollection of
    // every <script> in the document, in tree order. Like every collection frot
    // hands out it is a snapshot taken at the read, where Firefox's is one live
    // object (`document.scripts === document.scripts`).
    scripts: function () {
      return g.__frot_elems(query(this, 'script'));
    },
    defaultView: function () {
      return this === g.document ? g : null;
    },
    // The classic script executing right now (js.md §4.1), `null` between
    // scripts and during module evaluation. Turbopack/Next chunks derive their
    // own URL from it (bl-a19d). A getter over the host's cell, not a stored
    // field: the host owns the fact, so a script that throws cannot strand a
    // stale one here.
    currentScript: function () {
      return this === g.document ? wrap(g.__frot_current_script()) : null;
    },
  });
  g.__frot_onevent(P, 'onreadystatechange', true); // [LegacyLenientThis]

  // document.referrer (bl-dc63): the Referer the document's navigation sent —
  // the wire's one fact, `''` when it sent none (a typed navigation's case).
  g.__frot_ifaceattrs(P, {
    referrer: function () {
      return this === g.document ? g.__frot_referrer() : '';
    },
  });
  // document.title (bl-dc63, HTML "document.title"): "the title element" is the
  // first `title` in tree order that is not SVG's or MathML's. Read: its child text, ASCII
  // whitespace stripped and collapsed. Write: its text replaced; with none, a
  // new one appended to the head; with no head, nothing (Firefox 153.0esr).
  function titleElement(doc) {
    var ids = query(doc, 'title');
    for (var i = 0; i < ids.length; i++) {
      if (g.__frot_ns(ids[i])[0] === XHTML) return wrap(ids[i]);
    }
    return null;
  }
  Object.defineProperty(P, 'title', {
    get: g.__frot_brand(function () {
      var t = titleElement(this);
      if (!t) return '';
      var text = g.__frot_children(slots(t).id).filter(function (id) {
        return g.__frot_kind(id) === 'text';
      }).map(function (id) {
        return g.__frot_text(id);
      }).join('');
      return text.replace(/[\t\n\f\r ]+/g, ' ').replace(/^ | $/g, '');
    }, 'get title'),
    set: g.__frot_brand(function (v) {
      var t = titleElement(this), head = this.head;
      if (!t && !head) return;
      if (!t) t = head.appendChild(this.createElement('title'));
      t.textContent = String(v);
    }, 'set title'),
    enumerable: true,
    configurable: true,
  });

  // "The body element" is the first body **or frameset** in the document (HTML
  // §3.1.5) — the two the setter accepts, so the pair is one rule read one way
  // and written the other. Writable, as in a browser: the assignment REPLACES
  // the current body — `replaceChild` under a type rule, not a stored field, so
  // the arena stays the one home for which element that is (bl-273b).
  Object.defineProperty(P, 'body', {
    get: function () {
      return this.querySelector('body, frameset');
    },
    set: function (el) {
      var tag = el && el.tagName;
      if (tag !== 'BODY' && tag !== 'FRAMESET') {
        throw g.__frot_domerror(
          'HierarchyRequestError',
          'Document.body: The new body must be either a body or frameset element'
        );
      }
      var old = this.body;
      if (old) old.parentNode.replaceChild(el, old);
      else this.documentElement.appendChild(el);
    },
    configurable: true,
  });
})(globalThis);
