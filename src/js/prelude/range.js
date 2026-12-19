// Range (bl-7b6b, js.md §19): the boundary points, the ways to set them,
// toString and createContextualFragment — what Turbo and template libraries
// use to parse markup whose scripts run once inserted. Shapes, messages and
// answers are Firefox 153.0esr's (identity.md §3.19 rig; js/tests/range/).
// A boundary point is (node id, offset) in the range's slots. Residuals: a
// range is not live (a mutation does not move its boundary points), and the
// content and comparison methods (cloneContents … intersectsNode,
// getClientRects) are not built.
(function (g) {
  'use strict';
  var slots = g.__frot_slots;
  var BAD_NODE = 'The supplied node is incorrect or has an incorrect ancestor for this operation.';

  function invalid() {
    return g.__frot_domerror('InvalidNodeTypeError', BAD_NODE);
  }
  function argc(where, need, got) {
    if (got < need)
      throw new TypeError('Range.' + where + ': At least ' + need + ' argument' + (need > 1 ? 's' : '')
        + ' required, but only ' + got + ' passed');
  }
  // The node id an argument names, or WebIDL's TypeError.
  function nodeArg(where, n) {
    var id = n !== null && (typeof n === 'object' || typeof n === 'function') ? slots(n).id : undefined;
    if (typeof id !== 'number') throw new TypeError('Range.' + where + ': Argument 1 does not implement interface Node.');
    return id;
  }
  function parent(id) {
    var p = g.__frot_parent(id);
    return p === null || p === undefined ? null : p;
  }
  function index(id) {
    return g.__frot_children(parent(id)).indexOf(id);
  }
  // A node's length (DOM): a doctype's 0, character data's, else its children.
  function length(id) {
    var kind = g.__frot_kind(id);
    if (kind === 'doctype') return 0;
    return kind === 'text' || kind === 'comment' ? g.__frot_wrap(id).data.length : g.__frot_children(id).length;
  }
  // Where a boundary point sits in tree order: its node's child indices from
  // the root, then its offset. Comparing two of these, a shorter prefix first,
  // is DOM's "position of a boundary point".
  function key(id, offset) {
    var k = [offset];
    for (var n = id; parent(n) !== null; n = parent(n)) k.unshift(index(n));
    return { root: n, at: k };
  }
  function before(a, b) {
    for (var i = 0; i < a.length && i < b.length; i++) if (a[i] !== b[i]) return a[i] < b[i];
    return a.length < b.length;
  }
  function point(st, end) {
    return end ? key(st.endId, st.endOffset) : key(st.startId, st.startOffset);
  }

  // DOM "set the start or end": a point in another tree, or past the other
  // end, collapses the range to it.
  function set(range, end, id, offset) {
    if (g.__frot_kind(id) === 'doctype') throw invalid();
    if (offset > length(id))
      throw g.__frot_domerror('IndexSizeError', 'Index or size is negative or greater than the allowed amount');
    var st = slots(range);
    var bp = key(id, offset);
    var other = point(st, !end);
    var moveOther = bp.root !== other.root || (end ? before(bp.at, other.at) : before(other.at, bp.at));
    if (end || moveOther) {
      st.endId = id;
      st.endOffset = offset;
    }
    if (!end || moveOther) {
      st.startId = id;
      st.startOffset = offset;
    }
  }
  function init(range, doc) {
    var st = slots(range);
    st.startId = st.endId = doc;
    st.startOffset = st.endOffset = 0;
    return range;
  }

  var AbstractRange = g.__frot_iface('AbstractRange');
  function wrapped(key) {
    return function () {
      return g.__frot_wrap(slots(this)[key]);
    };
  }
  g.__frot_ifaceattrs(AbstractRange.prototype, {
    startContainer: wrapped('startId'),
    startOffset: null,
    endContainer: wrapped('endId'),
    endOffset: null,
    collapsed: function () {
      var st = slots(this);
      return st.startId === st.endId && st.startOffset === st.endOffset;
    },
  });
  var Range = g.__frot_iface('Range', null, function (inst) {
    init(inst, g.__frot_document);
  });
  g.__frot_extends(Range, AbstractRange);

  function setter(name, end) {
    return function (node, offset) {
      argc(name, 2, arguments.length);
      set(this, end, nodeArg(name, node), offset >>> 0);
    };
  }
  // setStartBefore and its three siblings: the point beside a node.
  function beside(name, end, after) {
    return function (node) {
      argc(name, 1, arguments.length);
      var id = nodeArg(name, node);
      var p = parent(id);
      if (p === null) throw invalid();
      set(this, end, p, index(id) + (after ? 1 : 0));
    };
  }
  // The text a range holds: each Text node it touches, cut at its ends.
  function text(st) {
    var start = point(st, false).at;
    var end = point(st, true).at;
    var out = '';
    (function walk(id) {
      if (g.__frot_kind(id) === 'text') {
        var data = g.__frot_wrap(id).data;
        if (!before(key(id, data.length).at, start) && before(key(id, 0).at, end)) {
          out += data.slice(id === st.startId ? st.startOffset : 0, id === st.endId ? st.endOffset : data.length);
        }
      }
      g.__frot_children(id).forEach(walk);
    })(key(st.startId, 0).root);
    return out;
  }
  g.__frot_ifaceops(Range.prototype, {
    setStart: setter('setStart', false),
    setEnd: setter('setEnd', true),
    setStartBefore: beside('setStartBefore', false, false),
    setStartAfter: beside('setStartAfter', false, true),
    setEndBefore: beside('setEndBefore', true, false),
    setEndAfter: beside('setEndAfter', true, true),
    collapse: function collapse() {
      var st = slots(this);
      if (arguments[0]) {
        st.endId = st.startId;
        st.endOffset = st.startOffset;
      } else {
        st.startId = st.endId;
        st.startOffset = st.endOffset;
      }
    },
    selectNode: function selectNode(node) {
      argc('selectNode', 1, arguments.length);
      var id = nodeArg('selectNode', node);
      var p = parent(id);
      if (p === null) throw invalid();
      var st = slots(this);
      st.startId = st.endId = p;
      st.startOffset = index(id);
      st.endOffset = st.startOffset + 1;
    },
    selectNodeContents: function selectNodeContents(node) {
      argc('selectNodeContents', 1, arguments.length);
      var id = nodeArg('selectNodeContents', node);
      if (g.__frot_kind(id) === 'doctype') throw invalid();
      var st = slots(this);
      st.startId = st.endId = id;
      st.startOffset = 0;
      st.endOffset = length(id);
    },
    cloneRange: function cloneRange() {
      var copy = Object.create(Range.prototype);
      Object.assign(slots(copy), slots(this));
      return copy;
    },
    detach: function detach() {},
    // HTML "createContextualFragment": the markup parsed in the context of
    // the start node's element (a <body> for a document, a fragment or an
    // <html>), its scripts left to run once the fragment is inserted.
    createContextualFragment: function createContextualFragment(markup) {
      argc('createContextualFragment', 1, arguments.length);
      var id = slots(this).startId;
      var kind = g.__frot_kind(id);
      var el = kind === 'element' ? id : kind === 'text' || kind === 'comment' ? parent(id) : null;
      var tag = el === null || g.__frot_kind(el) !== 'element' ? 'html' : g.__frot_tag(el);
      return g.__frot_wrap(g.__frot_fragment(String(markup), tag === 'html' ? 'body' : tag, false, true));
    },
    toString: function toString() {
      return text(slots(this));
    },
  });
  g.__frot_ifaceattrs(Range.prototype, {
    // The deepest node holding both boundary points' nodes.
    commonAncestorContainer: function () {
      var st = slots(this);
      var ups = [];
      for (var n = st.startId; n !== null; n = parent(n)) ups.push(n);
      for (var m = st.endId; ups.indexOf(m) < 0; m = parent(m));
      return g.__frot_wrap(m);
    },
  });
  var HOW = { START_TO_START: 0, START_TO_END: 1, END_TO_END: 2, END_TO_START: 3 };
  [Range.prototype, Range].forEach(function (o) {
    Object.keys(HOW).forEach(function (k) {
      Object.defineProperty(o, k, { value: HOW[k], enumerable: true });
    });
  });

  g.__frot_ifaceops(g.Document.prototype, {
    createRange: function createRange() {
      return init(Object.create(Range.prototype), slots(this).id);
    },
  });
})(globalThis);
