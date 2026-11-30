//! A form's reset and submission (bl-435e): `formsubmit/probe.js` resets,
//! submits and request-submits forms with every kind of control and submitter;
//! `formsubmit/firefox153.json` is what Firefox 153.0esr answered (identity.md
//! §3.19 rig, over `formsubmit/page.html`). frot must answer every key the
//! same but `resetValues`: frot keeps no dirty value — setting an input's
//! `value` writes its attribute — so reset has none to restore (js.md §15.6).
//! The capture is the oracle.

use serde_json::Value;

use super::drive;

const PROBE: &str = include_str!("formsubmit/probe.js");
const PAGE: &str = include_str!("formsubmit/page.html");
const CAPTURE: &str = include_str!("formsubmit/firefox153.json");

const DECLARED: [(&str, &str); 1] = [("resetValues", "typed | typed | dflt")];

#[test]
fn every_form_submission_answer_is_firefox_153s() {
    let page = PAGE.replace(
        "</body>",
        &format!(
            "<script>var resolve=function(o){{document.documentElement\
             .setAttribute('data-out',JSON.stringify(o))}};\n{PROBE}</script></body>"
        ),
    );
    let (doc, report) = drive(&page);
    // `submitNoEvent`'s submit() is a navigation, refused and counted.
    assert_eq!(report.errors, 1);
    let html = doc.find_by_tag("html")[0];
    let out = doc.element(html).unwrap().attr("data-out").unwrap();
    let got: Value = serde_json::from_str(out).unwrap();
    let want: Value = serde_json::from_str(CAPTURE).unwrap();
    let want = want.as_object().unwrap();
    assert_eq!(want.len(), 14);
    let wrong: Vec<String> = want
        .iter()
        .filter(|(k, v)| {
            let declared = DECLARED.iter().find(|d| d.0 == k.as_str());
            got[k.as_str()] != declared.map_or((*v).clone(), |d| Value::from(d.1))
        })
        .map(|(k, v)| format!("{k}:\n got {}\nwant {v}", got[k.as_str()]))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
