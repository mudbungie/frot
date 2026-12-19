// Node's data members — `nodeValue` and `textContent` — its node-type and
// document-position constants, and CharacterData's `data` and `length`, split
// from node.js on the seam its member order already draws: these follow every
// other Node member on the prototype (identity.md §3.21), so this file loads
// right after node.js.
(function (g) {
  'use strict';
  var slots = g.__frot_slots;
  var Node = g.Node;

  // Character data IS its arena text, an attribute's its value; an element or
  // doctype has no node value.
  function data(n) {
    return slots(n).attr ? n.value : g.__frot_text(slots(n).id);
  }
  // `null` is the empty string ([LegacyNullToEmptyString] on `data`; `nodeValue`
  // is nullable), measured on 153.0esr for both.
  function setData(v) {
    var text = v === null ? '' : String(v);
    if (slots(this).attr) this.value = text;
    else g.__frot_set_text(slots(this).id, text);
  }
  function rw(proto, key, get, set) {
    Object.defineProperty(proto, key, {
      get: g.__frot_brand(get, 'get ' + key),
      set: g.__frot_brand(set, 'set ' + key),
      enumerable: true,
      configurable: true,
    });
  }
  rw(
    Node.prototype,
    'nodeValue',
    function () {
      return this instanceof g.CharacterData || slots(this).attr ? data(this) : null;
    },
    function (v) {
      if (this instanceof g.CharacterData || slots(this).attr) setData.call(this, v);
    }
  );
  // Setting an element's textContent replaces its children with one text node,
  // or with none for the empty string; `null` is the empty string
  // ([LegacyNullToEmptyString]). A document and a doctype have none: the read
  // is `null` and the write does nothing (measured).
  var TEXTLESS = { document: true, doctype: true };
  function textless(n) {
    return !slots(n).attr && TEXTLESS[g.__frot_kind(slots(n).id)];
  }
  rw(
    Node.prototype,
    'textContent',
    function () {
      return textless(this) ? null : data(this);
    },
    function (v) {
      var text = v === null || v === undefined ? '' : String(v);
      if (textless(this)) return;
      if (this instanceof g.CharacterData || slots(this).attr) return setData.call(this, text);
      g.__frot_clear(this);
      if (text) g.__frot_insert_child(slots(this).id, g.__frot_create_text(text), null);
    }
  );

  // The constants sit on the interface object AND its prototype, read-only and
  // non-configurable, as measured.
  ('ELEMENT_NODE ATTRIBUTE_NODE TEXT_NODE CDATA_SECTION_NODE ENTITY_REFERENCE_NODE ENTITY_NODE ' +
    'PROCESSING_INSTRUCTION_NODE COMMENT_NODE DOCUMENT_NODE DOCUMENT_TYPE_NODE DOCUMENT_FRAGMENT_NODE ' +
    'NOTATION_NODE DOCUMENT_POSITION_DISCONNECTED DOCUMENT_POSITION_PRECEDING ' +
    'DOCUMENT_POSITION_FOLLOWING DOCUMENT_POSITION_CONTAINS DOCUMENT_POSITION_CONTAINED_BY ' +
    'DOCUMENT_POSITION_IMPLEMENTATION_SPECIFIC')
    .split(' ')
    .forEach(function (name, i) {
      var value = i < 12 ? i + 1 : 1 << (i - 12);
      [Node, Node.prototype].forEach(function (o) {
        Object.defineProperty(o, name, { value: value, enumerable: true });
      });
    });

  // CharacterData: `remove` (ChildNode, shared with Element and DocumentType in
  // elem2.js), then `data` and `length`.
  rw(g.CharacterData.prototype, 'data', function () {
    return data(this);
  }, setData);
  g.__frot_ifaceattrs(g.CharacterData.prototype, {
    length: function () {
      return data(this).length;
    },
  });
})(globalThis);
