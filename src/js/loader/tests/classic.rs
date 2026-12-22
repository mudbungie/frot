//! `import()` from classic-script code (js.md §4.1, `bl-675a`): the specifier
//! resolves against the importing script's base URL — an external script's own
//! URL, the document base URL for code that has none. Each expectation is a
//! row of the Firefox 153.0esr table in js.md §4.1; the page writes every
//! module's `import.meta.url` (minus the site root) onto `<html>`.

use std::fs;
use std::path::Path;

use super::{drive_at, page_url, tmpdir};
use crate::dom::{Document, NodeKind};

/// What every page defines first: `rec(key)` returns the pair of handlers that
/// record where an `import()` landed, or that it was refused.
const REC: &str = "<script>function rec(k) { \
     var set = function (v) { document.documentElement.setAttribute('data-' + k, v); }; \
     return [function (m) { set(m.u.replace(ROOT, '')); }, function () { set('refused'); }]; }\
   </script>";

/// The imports one classic script makes, each under `tag` + a suffix: at top
/// level, from a timer, a listener, a handler attribute it sets, a microtask,
/// `new Function`, and by absolute path and bare name.
fn cases(tag: &str) -> String {
    format!(
        "import('./m.js').then(...rec('{tag}'));\
         function {tag}Fn(k) {{ import('./m.js').then(...rec(k)); }}\
         setTimeout(function () {{ import('./m.js').then(...rec('{tag}-timer')); }}, 0);\
         (function () {{\
           var b = document.createElement('button');\
           b.setAttribute('onclick', \"import('./m.js').then(...rec('{tag}-attribute'))\");\
           document.documentElement.appendChild(b); b.dispatchEvent(new Event('click'));\
           var c = document.createElement('button');\
           c.addEventListener('click', function () {{ import('./m.js').then(...rec('{tag}-listener')); }});\
           document.documentElement.appendChild(c); c.dispatchEvent(new Event('click'));\
         }})();\
         Promise.resolve().then(function () {{ import('./m.js').then(...rec('{tag}-microtask')); }});\
         new Function(\"import('./m.js').then(...rec('{tag}-function'))\")();\
         import(ROOT + 'abs/m.js').then(...rec('{tag}-absolute'));\
         import('bare').then(...rec('{tag}-bare'));"
    )
}

/// A site under `dir`: `m.js` (a module exporting its own URL) in every
/// directory an import may land in, and the external classic script
/// `p/js/ext.js`, which also calls a function the inline script defined.
fn site(dir: &Path) -> String {
    for sub in ["p", "p/js", "b", "b/js", "abs"] {
        fs::create_dir_all(dir.join(sub)).unwrap();
        fs::write(
            dir.join(sub).join("m.js"),
            "export const u = import.meta.url;",
        )
        .unwrap();
    }
    let ext = cases("ext") + "inlineFn('inline-fn-called-by-ext');";
    fs::write(dir.join("p/js/ext.js"), &ext).unwrap();
    fs::write(dir.join("b/js/ext.js"), &ext).unwrap();
    url::Url::from_directory_path(dir).unwrap().to_string()
}

/// The page at `<root>p/page.html`: the recorder, an inline classic script, the
/// external one, and an inline call into the external script's function.
fn page(root: &str, head: &str) -> String {
    format!(
        "<html><head>{head}<script>var ROOT = '{root}';</script>{REC}</head><body>\
         <script>{}</script><script src='js/ext.js'></script>\
         <script>extFn('ext-fn-called-by-inline');</script></body></html>",
        cases("inline")
    )
}

fn recorded(doc: &Document, key: &str) -> String {
    let NodeKind::Element(el) = &doc.node(doc.find_by_tag("html")[0]).kind else {
        unreachable!("html is an element")
    };
    el.attr(&format!("data-{key}")).unwrap_or("<absent>").into()
}

/// Every row of one page: code of the inline script resolves against
/// `document` (the document base URL), code of the external one against
/// `script` (its own URL) — but a handler attribute and `new Function` code
/// have no script URL, whoever made them.
fn assert_rows(doc: &Document, document: &str, script: &str) {
    let rows = [
        ("inline", document),
        ("inline-timer", document),
        ("inline-listener", document),
        ("inline-attribute", document),
        ("inline-microtask", document),
        ("inline-function", document),
        ("inline-fn-called-by-ext", document),
        ("ext", script),
        ("ext-timer", script),
        ("ext-listener", script),
        ("ext-microtask", script),
        ("ext-fn-called-by-inline", script),
        ("ext-attribute", document),
        // Declared: Firefox resolves this one against the script's URL.
        ("ext-function", document),
    ];
    for (key, dir) in rows {
        assert_eq!(recorded(doc, key), format!("{dir}m.js"), "{key}");
    }
    for tag in ["inline", "ext"] {
        assert_eq!(recorded(doc, &format!("{tag}-absolute")), "abs/m.js");
        assert_eq!(recorded(doc, &format!("{tag}-bare")), "refused");
    }
}

#[test]
fn a_classic_scripts_import_resolves_against_its_scripts_base_url() {
    let dir = tmpdir("classic");
    let root = site(&dir);
    let (doc, r) = drive_at(&page(&root, ""), &page_url(&dir.join("p")));
    assert_eq!((r.scripts, r.errors, r.settled()), (5, 0, true));
    assert_rows(&doc, "p/", "p/js/");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_base_element_moves_the_inline_scripts_base_and_the_external_scripts_url() {
    // `<base href>` is the document base URL, and it is what the external
    // script's `src` resolved against — so its own URL moved with it.
    let dir = tmpdir("classic-base");
    let root = site(&dir);
    let head = format!("<base href='{root}b/'>");
    let (doc, r) = drive_at(&page(&root, &head), &page_url(&dir.join("p")));
    assert_eq!((r.scripts, r.errors, r.settled()), (5, 0, true));
    assert_rows(&doc, "b/", "b/js/");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_inserted_inline_script_resolves_against_the_document_base() {
    let dir = tmpdir("classic-inserted");
    let root = site(&dir);
    let html = format!(
        "<html><head><script>var ROOT = '{root}';</script>{REC}</head><body><script>\
         var s = document.createElement('script');\
         s.textContent = \"import('./m.js').then(...rec('inserted'))\";\
         document.body.appendChild(s);</script></body></html>"
    );
    let (doc, r) = drive_at(&html, &page_url(&dir.join("p")));
    assert_eq!(r.errors, 0);
    assert_eq!(recorded(&doc, "inserted"), "p/m.js");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_page_with_no_url_has_no_base_to_resolve_a_classic_import_against() {
    // The document base is then the bogus page URL itself: the import is
    // refused — a rejected promise the page may catch, not a panic.
    let html = format!(
        "<html><head><script>var ROOT = '';</script>{REC}</head><body>\
         <script>import('./m.js').then(...rec('lost'))</script></body></html>"
    );
    let (doc, r) = drive_at(&html, "not a url");
    assert_eq!(r.errors, 0);
    assert_eq!(recorded(&doc, "lost"), "refused");
}
