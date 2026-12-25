// Final native-code sweep (identity.md §8, bl-3972 / bl-3926). frot's web APIs
// are implemented in the JS prelude over `__frot_*` syscalls, so an un-branded
// `fetch.toString()` / `querySelector.toString()` would disclose prelude source
// and the syscall name `frot`. This runs LAST and routes the whole existing
// surface through the ONE registry brand.js owns — no second toString wrapper,
// no per-call-site patch. Page scripts have not run yet, so every function
// reachable here is either a genuine engine built-in or a frot web API; both
// legitimately read as `[native code]`. The six later capability balls
// (canvas/WebGL/audio/indexedDB/Worker/permissions) brand their own additions
// via __frot_brand as they define them.
(function (g) {
  'use strict';
  var brand = g.__frot_brand;

  // Brand every function-valued and accessor property directly on `obj`.
  function sweep(obj) {
    Object.getOwnPropertyNames(obj).forEach(function (k) {
      var d = Object.getOwnPropertyDescriptor(obj, k);
      if (!d) return;
      if (typeof d.value === 'function') brand(d.value, d.value.name || k);
      if (typeof d.get === 'function') brand(d.get, 'get ' + k);
      if (typeof d.set === 'function') brand(d.set, 'set ' + k);
    });
  }

  // Walk an object's own props then its prototype chain up to (not including)
  // Object.prototype — reaching the Node/Element/Document methods a page probes.
  function sweepChain(obj) {
    while (obj && obj !== Object.prototype) {
      sweep(obj);
      obj = Object.getPrototypeOf(obj);
    }
  }

  // `constructor` last on every interface prototype (identity.md §3.15). Here
  // because here is where every prototype is finally complete: this is the one
  // place that runs after every module.
  //
  // First, the DOM interfaces whose members several modules define (bl-78cb):
  // each is put in the order Firefox 153.0esr's prototype lists the members
  // frot implements (identity.md §3.21), and made enumerable as WebIDL members
  // are. One pass here instead of a definition order threaded through a dozen
  // files; `tests/fixtures/js/dom-interfaces.json` holds the measured lists a
  // test checks every prototype against.
  // GlobalEventHandlers (handlers.js), whose `onerror` the binary lists last:
  // after `dataset` on an element, after the other handlers on a document.
  var ON = g.__frot_handler_names.replace(' onerror', '');
  var ORDER = {
    Element: 'getAttributeNames getAttribute getAttributeNS toggleAttribute setAttribute setAttributeNS ' +
      'removeAttribute removeAttributeNS hasAttribute hasAttributeNS hasAttributes closest matches webkitMatchesSelector getElementsByTagName getElementsByTagNameNS ' +
      'getElementsByClassName mozMatchesSelector getAttributeNode setAttributeNode removeAttributeNode getAttributeNodeNS ' +
      'setAttributeNodeNS getBoundingClientRect insertAdjacentHTML attachShadow setHTMLUnsafe getHTML ' +
      'remove prepend append querySelector ' +
      'querySelectorAll namespaceURI prefix localName tagName id className classList attributes clientWidth clientHeight ' +
      'innerHTML outerHTML shadowRoot assignedSlot slot previousElementSibling nextElementSibling ' +
      'children firstElementChild lastElementChild childElementCount',
    HTMLElement: 'attachInternals showPopover hidePopover togglePopover focus blur title hidden popover style offsetParent offsetTop offsetLeft offsetWidth offsetHeight ' + ON + ' dataset autofocus onerror',
    SVGElement: 'focus blur style ' + ON + ' dataset autofocus onerror',
    CharacterData: 'remove data length previousElementSibling nextElementSibling',
    DocumentFragment: 'getElementById prepend append querySelector querySelectorAll children ' +
      'firstElementChild lastElementChild childElementCount',
    Document: 'getElementsByTagName getElementsByTagNameNS getElementsByClassName createElement createElementNS ' +
      'createDocumentFragment createTextNode createComment importNode adoptNode createEvent createRange createNodeIterator ' +
      'createTreeWalker createAttribute createAttributeNS getElementsByName ' +
      'hasFocus getSelection getElementById prepend append querySelector querySelectorAll implementation URL ' +
      'documentURI compatMode characterSet contentType doctype documentElement referrer cookie ' +
      'readyState title body head images links forms scripts defaultView onreadystatechange currentScript hidden ' +
      'visibilityState activeElement adoptedStyleSheets ' + ON + ' onerror children firstElementChild ' +
      'lastElementChild childElementCount',
    HTMLLinkElement: 'disabled href rel relList type',
    HTMLAnchorElement: 'download ping rel referrerPolicy relList text coords charset name rev shape href ' +
      'target hreflang type',
    HTMLAreaElement: 'alt coords shape download ping rel referrerPolicy relList noHref href target hreflang type',
    // The Web Audio surface (bl-bd3d), in the binary's relative order.
    BaseAudioContext: 'resume createBuffer createBufferSource createAnalyser createGain createBiquadFilter ' +
      'createDynamicsCompressor createOscillator destination sampleRate currentTime state onstatechange',
    AudioContext: 'suspend close baseLatency outputLatency',
    OfflineAudioContext: 'startRendering length oncomplete',
    AudioNode: 'connect disconnect context numberOfInputs numberOfOutputs channelCount channelCountMode ' +
      'channelInterpretation',
    HTMLFieldSetElement: 'checkValidity reportValidity setCustomValidity disabled form name type elements ' +
      'willValidate validity validationMessage',
    // The constraint validation members (bl-27b2) where Firefox 153.0esr lists them.
    HTMLInputElement: 'stepUp stepDown checkValidity reportValidity setCustomValidity select setRangeText ' +
      'setSelectionRange showPicker accept alt autocomplete defaultChecked checked colorSpace dirName disabled ' +
      'form files formAction formEnctype formMethod formNoValidate formTarget height indeterminate list max ' +
      'maxLength min minLength multiple name pattern placeholder readOnly required size src step type ' +
      'defaultValue value valueAsDate valueAsNumber width willValidate validity validationMessage labels',
    HTMLTextAreaElement: 'checkValidity reportValidity setCustomValidity select setRangeText setSelectionRange ' +
      'autocomplete cols dirName disabled form maxLength minLength name placeholder readOnly required rows wrap ' +
      'type defaultValue value textLength willValidate validity validationMessage labels',
    HTMLButtonElement: 'checkValidity reportValidity setCustomValidity disabled form formAction formEnctype ' +
      'formMethod formNoValidate formTarget name type value willValidate validity validationMessage labels',
    HTMLOutputElement: 'checkValidity reportValidity setCustomValidity htmlFor form name type defaultValue ' +
      'value willValidate validity validationMessage labels',
    HTMLIFrameElement: 'src srcdoc name width height contentDocument contentWindow',
    HTMLFormElement: 'submit requestSubmit reset checkValidity reportValidity acceptCharset action autocomplete enctype ' +
      'encoding method name noValidate target rel relList elements length',
    HTMLObjectElement: 'checkValidity reportValidity setCustomValidity getSVGDocument data type name useMap ' +
      'form width height contentDocument contentWindow willValidate validity validationMessage',
    HTMLSelectElement: 'item namedItem add remove checkValidity reportValidity setCustomValidity showPicker ' +
      'autocomplete disabled form multiple name required size type options length selectedOptions ' +
      'selectedIndex value willValidate validity validationMessage labels',
    HTMLOptionElement: 'disabled form label defaultSelected selected value text index',
    HTMLOptGroupElement: 'disabled label',
    HTMLLIElement: 'value type',
    HTMLParamElement: 'value type',
    HTMLScriptElement: 'src type noModule charset async defer crossOrigin referrerPolicy text ' +
      'fetchPriority event htmlFor integrity',
    HTMLDialogElement: 'show showModal close requestClose open returnValue',
    HTMLSourceElement: 'src type srcset sizes media width height',
    HTMLImageElement: 'decode alt src srcset crossOrigin useMap referrerPolicy isMap width height ' +
      'decoding loading fetchPriority naturalWidth naturalHeight complete name align hspace vspace ' +
      'longDesc border sizes currentSrc lowsrc x y',
  };
  // The tag-specific members sit in this relative order on every HTML<Tag>
  // interface but the four named above.
  var TAGGED = 'getContext toDataURL defaultChecked checked disabled form indeterminate name src srcdoc rel ' +
    'relList href ' +
    'type defaultValue defaultSelected selected ' +
    'value width height contentDocument contentWindow';
  Object.getOwnPropertyNames(g).forEach(function (name) {
    if (!ORDER[name] && !/^HTML.+Element$/.test(name)) return;
    var proto = g[name].prototype;
    (ORDER[name] || TAGGED).split(' ').forEach(function (k) {
      var d = Object.getOwnPropertyDescriptor(proto, k);
      if (!d) return;
      delete proto[k];
      d.enumerable = true;
      Object.defineProperty(proto, k, d);
    });
  });
  var built = g.__frot_iface_seal();

  // Every member of every interface checks its receiver (js.md §20), as
  // Firefox 153.0esr's do: a getter, setter or operation called on anything
  // that does not implement its interface — the prototype itself included —
  // throws "'<member>' called on an object that does not implement interface
  // <I>.", and a promise-returning one (marked where it is defined, through
  // `__frot_promised`) rejects with it. A null or undefined receiver is the
  // window (WebIDL); another window's object passes by its chain's interface
  // names. One function under two keys (`entries` and @@iterator) stays one
  // function, and Array.prototype's, which a list interface shares, stay
  // Array's: they take any receiver.
  var isProto = Object.prototype.isPrototypeOf, TAG = Symbol.toStringTag;
  var promised = g.__frot_promised, lenient = g.__frot_lenient, arrays = new Set();
  Object.getOwnPropertyNames(Array.prototype).forEach(function (k) {
    arrays.add(Array.prototype[k]);
  });
  function implementsIface(o, P, name) {
    if (isProto.call(P, o)) return true;
    for (var q = Object.getPrototypeOf(Object(o)); q; q = Object.getPrototypeOf(q)) {
      var d = Object.getOwnPropertyDescriptor(q, TAG);
      if (d && d.value === name) return true;
    }
    return false;
  }
  function guard(fn, member, P, name) {
    var w = function () {
      if (implementsIface(this == null ? g : this, P, name)) return fn.apply(this, arguments);
      if (lenient.has(fn)) return undefined;
      var e = new TypeError("'" + member + "' called on an object that does not implement interface "
        + name + '.');
      if (promised.has(fn)) return Promise.reject(e);
      throw e;
    };
    Object.defineProperty(w, 'length', { value: fn.length, configurable: true });
    return brand(w, member);
  }
  built.forEach(function (C) {
    var P = C.prototype, name = C.name, made = new Map();
    Reflect.ownKeys(P).forEach(function (k) {
      var d = Object.getOwnPropertyDescriptor(P, k), f = d.value;
      if (k === 'constructor') return;
      if (d.get) d.get = guard(d.get, 'get ' + String(k), P, name);
      if (d.set) d.set = guard(d.set, 'set ' + String(k), P, name);
      if (typeof f === 'function' && !arrays.has(f)) {
        if (!made.has(f)) made.set(f, guard(f, typeof k === 'string' ? k : f.name, P, name));
        d.value = made.get(f);
      }
      Object.defineProperty(P, k, d);
    });
  });

  sweep(g); // window's own methods + the raw __frot_* syscalls (source hidden)
  [g.document, g.navigator, g.screen, g.crypto, g.location, g.history].forEach(function (o) {
    if (o) sweepChain(o);
  });
})(globalThis);
