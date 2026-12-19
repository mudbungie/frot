//! `File` (`bl-1af2`), against what Firefox 153.0esr does with the same calls
//! (identity.md §3.20).

use super::{sess, Session};

fn page() -> Session {
    sess("<html><body></body></html>")
}

fn caught(s: &Session, expr: &str) -> String {
    s.eval(&format!(
        "(function(){{try{{return String({expr})}}catch(e){{return e.name+': '+e.message}}}})()"
    ))
    .unwrap()
}

#[test]
fn file_is_firefox_shaped() {
    let s = page();
    assert_eq!(
        caught(&s, "Object.getOwnPropertyNames(File.prototype)"),
        "name,lastModified,webkitRelativePath,constructor"
    );
    assert_eq!(
        caught(
            &s,
            "[File.length, File.name, Object.getPrototypeOf(File)===Blob, \
             Object.getPrototypeOf(File.prototype)===Blob.prototype, \
             ['name','lastModified','webkitRelativePath'].map(function(n){\
             var d=Object.getOwnPropertyDescriptor(File.prototype,n);return d.get.name+'/'+d.set})]"
        ),
        "2,File,true,true,get name/undefined,get lastModified/undefined,\
         get webkitRelativePath/undefined"
    );
}

#[test]
fn a_file_is_a_blob_with_a_name_and_a_time() {
    let s = page();
    s.eval("var f=new File(['ab','c'],'n.txt',{type:'Text/Plain',lastModified:5})")
        .unwrap();
    assert_eq!(
        caught(
            &s,
            "[f.name,f.size,f.type,f.lastModified,JSON.stringify(f.webkitRelativePath),String(f),\
             Object.getOwnPropertyNames(f).length,f instanceof Blob]"
        ),
        "n.txt,3,text/plain,5,\"\",[object File],0,true"
    );
    // Blob's members read a File; a slice of one is a plain Blob.
    assert_eq!(
        caught(
            &s,
            "[String(f.slice(0,2,'x/y')),f.slice(0,2) instanceof File,f.slice(0,2).size,\
             URL.createObjectURL(f).slice(0,5)]"
        ),
        "[object Blob],false,2,blob:"
    );
    // The name is a string, whatever was passed; a lone surrogate is replaced.
    assert_eq!(
        caught(
            &s,
            "[new File([],5).name,new File([],null).name,new File([],undefined).name,\
             new File([],'a/b').name,new File([],'a\\ud800b').name==='a\\ufffdb',\
             new File(new Set(['a','bc']),'a').size,new File([],'a',null).type,\
             new File(['a\\r\\nb'],'a',{endings:'native'}).size]"
        ),
        "5,null,undefined,a/b,true,3,,3"
    );
}

#[test]
fn last_modified_is_a_long_long_defaulting_to_now() {
    let s = page();
    assert_eq!(
        caught(
            &s,
            "['7',1.9,-3,NaN,null,Infinity,Math.pow(2,70),new Date(9)].map(function(v){\
             return new File([],'a',{lastModified:v}).lastModified})"
        ),
        "7,1,-3,0,0,0,0,9"
    );
    assert_eq!(
        caught(
            &s,
            "(function(){var a=Date.now(),m=new File([],'a').lastModified,\
             u=new File([],'a',{lastModified:undefined}).lastModified;\
             return [m>=a&&m<=Date.now(),u>=a,Number.isInteger(m)]})()"
        ),
        "true,true,true"
    );
}

#[test]
fn file_errors_are_firefoxs() {
    let s = page();
    let at = "TypeError: File constructor: ";
    for (expr, want) in [
        (
            "new File()",
            "At least 2 arguments required, but only 0 passed",
        ),
        (
            "new File([])",
            "At least 2 arguments required, but only 1 passed",
        ),
        (
            "new File(5,'a')",
            "Argument 1 can't be converted to a sequence.",
        ),
        (
            "new File('ab','a')",
            "Argument 1 can't be converted to a sequence.",
        ),
        (
            "new File(undefined,'a')",
            "Argument 1 can't be converted to a sequence.",
        ),
        (
            "new File(null,'a')",
            "Argument 1 can't be converted to a sequence.",
        ),
        (
            "new File({},'a')",
            "Argument 1 can't be converted to a sequence.",
        ),
        (
            "new File([],'a',5)",
            "Value can't be converted to a dictionary.",
        ),
        (
            "new File([],'a',{endings:'x'})",
            "'x' (value of 'endings' member of BlobPropertyBag) is not a valid value for \
             enumeration EndingType.",
        ),
    ] {
        assert_eq!(caught(&s, expr), format!("{at}{want}"), "{expr}");
    }
    // A Blob is no File: each getter brand-checks its receiver.
    for key in ["name", "lastModified", "webkitRelativePath"] {
        assert_eq!(
            caught(
                &s,
                &format!(
                    "Object.getOwnPropertyDescriptor(File.prototype,'{key}').get.call(new Blob([]))"
                )
            ),
            format!(
                "TypeError: 'get {key}' called on an object that does not implement interface File."
            )
        );
    }
}

#[test]
fn a_blob_in_a_formdata_reads_back_as_a_file() {
    let s = page();
    s.eval(
        "var b=new Blob(['z'],{type:'a/b'}),f=new File(['q'],'n',{lastModified:5,type:'t/t'}),\
         fd=new FormData(),t0=Date.now();\
         fd.append('k',b);fd.append('u',b,undefined);fd.append('n',b,null);fd.append('f',f);\
         fd.append('fu',f,undefined);fd.append('r',f,'other');fd.set('s',b,7)",
    )
    .unwrap();
    assert_eq!(
        caught(
            &s,
            "[String(fd.get('k')),fd.get('k').name,fd.get('k').type,fd.get('k').size,\
             fd.get('k')===fd.get('k'),fd.get('k').lastModified>=t0,fd.get('u').name,\
             fd.get('n').name,fd.get('s').name]"
        ),
        "[object File],blob,a/b,1,true,true,blob,null,7"
    );
    // A File is kept as itself; named, it is a renamed copy with its time and type.
    assert_eq!(
        caught(
            &s,
            "[fd.get('f')===f,fd.get('fu')===f,fd.get('r')===f,fd.get('r').name,\
             fd.get('r').lastModified,fd.get('r').type,fd.get('r').size]"
        ),
        "true,true,false,other,5,t/t,1"
    );
    assert_eq!(
        caught(&s, "new FormData().append('a','str','fn')"),
        "TypeError: FormData.append: Argument 2 is not an object."
    );
}
