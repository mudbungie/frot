//! An anchor's and an area's reflected members (bl-3720), against what Firefox
//! 153.0esr reads for the same markup and writes (identity.md §3.19 rig).

use super::sess;

#[test]
fn anchor_and_area_members_read_and_write_as_firefox() {
    let s = sess(
        "<body><a id=a href='' name=a3 coords=' 1,2 ' charset=X rev=R shape=CIRCLE download=d \
         ping=p target=t hreflang=en referrerpolicy=BOGUS>x<b>y</b></a>\
         <map><area id=r alt=A nohref referrerpolicy=Origin></map></body>",
    );
    let read = "var a = document.getElementById('a'), r = document.getElementById('r'); \
         ['name','coords','charset','rev','shape','download','ping','target','hreflang', \
          'referrerPolicy','text'].map(function (k) { return a[k]; }).join('|') + ' / ' + \
         ['alt','coords','shape','noHref','referrerPolicy','download','ping','target','hreflang'] \
          .map(function (k) { return r[k]; }).join('|')";
    assert_eq!(
        s.eval(read).unwrap(),
        "a3| 1,2 |X|R|CIRCLE|d|p|t|en||xy / A|||true|origin||||"
    );
    let write = "a.text = 'z'; r.noHref = false; var o = [a.innerHTML, r.hasAttribute('nohref')]; \
         r.noHref = 1; o.push(JSON.stringify(r.getAttribute('nohref'))); \
         a.referrerPolicy = 'UNSAFE-URL'; \
         o.push(a.getAttribute('referrerpolicy') + '/' + a.referrerPolicy); \
         a.name = null; o.push(a.getAttribute('name')); o.join(' ')";
    assert_eq!(
        s.eval(write).unwrap(),
        "z false \"\" UNSAFE-URL/unsafe-url null"
    );
}
