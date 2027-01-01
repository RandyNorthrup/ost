// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The compose box's rich text, as Teams' formatting bar edits it: formats
// applied to the QTextDocument behind a QML TextEdit (cxx-qt has no
// bindings for QTextCursor), and the document written out as the small,
// clean HTML OST turns into Teams' message HTML (src/api/messages.rs).
//
// The helper item (RichText, src/rich_text.rs) sits inside the TextEdit;
// every call finds the document through its parent.
#include <QtCore/QHash>
#include <QtCore/QJsonArray>
#include <QtCore/QJsonDocument>
#include <QtCore/QJsonObject>
#include <QtCore/QPointer>
#include <QtCore/QRegularExpression>
#include <QtCore/QSet>
#include <QtCore/QUuid>
#include <QtGui/QAbstractTextDocumentLayout>
#include <QtGui/QColor>
#include <QtGui/QFontMetricsF>
#include <QtGui/QGuiApplication>
#include <QtGui/QScreen>
#include <QtGui/QSyntaxHighlighter>
#include <QtGui/QTextBlock>
#include <QtGui/QTextCursor>
#include <QtGui/QTextDocument>
#include <QtGui/QTextDocumentFragment>
#include <QtGui/QTextFrame>
#include <QtGui/QTextLayout>
#include <QtGui/QTextList>
#include <QtGui/QTextObjectInterface>
#include <QtGui/QTextTable>
#include <QtQuick/QQuickItem>
#include <QtQuick/QQuickTextDocument>
#include <QtQuick/QQuickWindow>

#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <utility>

namespace {

// Our own marks on formats (not written by Qt's HTML export).
enum : int {
    InlineCode = QTextFormat::UserProperty + 1,    // char: inline code
    RuleBlock = QTextFormat::UserProperty + 5,     // block: a horizontal rule
    QuoteBlock = QTextFormat::UserProperty + 6,    // block: in a quote
    CodeBlockP = QTextFormat::UserProperty + 7,    // block: a code block line
    BlockLang = QTextFormat::UserProperty + 8,     // block: its code language
    HeadingWeight = QTextFormat::UserProperty + 9, // char: a heading's weight
    CodeAuto = QTextFormat::UserProperty + 10,     // block: its language auto-detected
    CodeRoom = QTextFormat::UserProperty + 11,     // char/block: room made beside received inline code
};

// Quotes and code blocks are marked paragraphs (QQuickTextEdit can't take
// frames added while it shows the document); QML draws Teams' quote box and
// code card behind each run. Their margins make room inside the box.
void normalize(QTextDocument *doc)
{
    QTextCursor c(doc);
    for (QTextBlock b = doc->begin(); b.isValid(); b = b.next()) {
        const QTextBlockFormat f = b.blockFormat();
        const bool q = f.boolProperty(QuoteBlock), code = f.boolProperty(CodeBlockP);
        const QTextBlockFormat pf = b.previous().isValid() ? b.previous().blockFormat() : QTextBlockFormat();
        const QTextBlockFormat nf = b.next().isValid() ? b.next().blockFormat() : QTextBlockFormat();
        const bool first = (q && !pf.boolProperty(QuoteBlock)) || (code && !pf.boolProperty(CodeBlockP));
        const bool last = (q && !nf.boolProperty(QuoteBlock)) || (code && !nf.boolProperty(CodeBlockP));
        QTextBlockFormat want = f;
        // Quote: 7 out, 7/15 in, a hairline; code: a 32 px header, 8/12 in
        // and a 42 px gutter for line numbers.
        want.setLeftMargin(q ? 16 : code ? 54 : 0);
        want.setRightMargin(q || code ? 16 : 0);
        want.setTopMargin(first ? (q ? 14 : 32 + 8 + 4) : 0);
        want.setBottomMargin(last ? (q ? 14 : 8 + 4) : 0);
        if (code)
            want.setLineHeight(24, QTextBlockFormat::FixedHeight);
        else if (f.lineHeightType() == QTextBlockFormat::FixedHeight && f.lineHeight() == 24)
            want.setLineHeight(100, QTextBlockFormat::ProportionalHeight);
        if (want != f) {
            c.setPosition(b.position());
            c.setBlockFormat(want);
        }
        // Code is Cascadia Mono 14, whatever was pasted or typed into it.
        if (code && b.length() > 1) {
            QTextCursor all(b);
            all.movePosition(QTextCursor::EndOfBlock, QTextCursor::KeepAnchor);
            QTextCharFormat mono;
            mono.setFontFamilies({QStringLiteral("Cascadia Mono")});
            mono.setProperty(QTextFormat::FontPixelSize, 14);
            bool needed = false;
            for (auto it = b.begin(); !it.atEnd(); ++it)
                if (it.fragment().charFormat().fontFamilies().toStringList()
                    != QStringList {QStringLiteral("Cascadia Mono")})
                    needed = true;
            if (needed)
                all.mergeCharFormat(mono);
        }
    }
}

const char *Mono = "Cascadia Mono";

// A link's colour in the box (Teams' #4F52B2).
QColor linkColor()
{
    return QColor(0x4F, 0x52, 0xB2);
}

// Teams' compose colours code blocks with highlight.js, folded into five
// classes (measured on winpc 2026-11-10, CKEditor's code block): strings
// and numbers #237B4B; keywords, types, meta and tag names #4F52B2;
// functions being defined, class names, built-ins and attributes #C4314B;
// comments #707070; the rest #242424. (Dark colours: Fluent's dark
// foregrounds for the same roles; not measured.)
struct CodeLang
{
    QSet<QString> keywords; // hljs keyword, type, meta, name
    QSet<QString> builtins; // hljs built_in
    QSet<QString> defs;     // the next word is a title (function or class)
    QStringList line;       // line comment openers
    QString open, close;    // block comment
    QString quotes = QStringLiteral("\"'");
    bool noCase = false;   // SQL, VB, DOS, KQL…
    bool markup = false;   // XML, HTML, JSX tags
    bool css = false;      // property: value
    bool jsonKeys = false; // "key": → attr
    bool calls = false;    // name( is a function (hljs' title.function.invoke)
};

QSet<QString> words(const char *list)
{
    QSet<QString> out;
    for (const QString &w : QString::fromLatin1(list).split(QLatin1Char(' '), Qt::SkipEmptyParts))
        out.insert(w);
    return out;
}

const CodeLang *codeLang(const QString &id)
{
    static QHash<QString, CodeLang> langs;
    if (langs.isEmpty()) {
        const QStringList slash {QStringLiteral("//")}, hash {QStringLiteral("#")};
        const QString cOpen = QStringLiteral("/*"), cClose = QStringLiteral("*/");
        auto c_like = [&](const char *kw, const char *bi, const char *defs) {
            CodeLang l;
            l.keywords = words(kw);
            l.builtins = words(bi);
            l.defs = words(defs);
            l.line = slash;
            l.open = cOpen;
            l.close = cClose;
            return l;
        };
        const char *cKw
                = "auto break case char const continue default do double else enum extern float for goto if inline int "
                  "long register restrict return short signed sizeof static struct switch typedef union unsigned void "
                  "volatile while bool _Bool true false NULL #include #define #ifdef #ifndef #endif #if #else #pragma";
        langs[QStringLiteral("c")]
                = c_like(cKw, "printf malloc free memcpy strlen sizeof fprintf scanf puts", "struct enum union");
        langs[QStringLiteral("cpp")] = c_like(
                (QByteArray(cKw)
                 + " class namespace template typename public private protected virtual override final new delete this "
                   "using try catch throw nullptr constexpr noexcept operator friend explicit mutable static_cast "
                   "dynamic_cast reinterpret_cast const_cast decltype concept requires co_await co_return co_yield")
                        .constData(),
                "std cout cin endl string vector map set make_unique make_shared move printf",
                "class struct enum union namespace");
        langs[QStringLiteral("cpp")].calls = true;
        langs[QStringLiteral("objectivec")] = c_like(
                (QByteArray(cKw)
                 + " @interface @implementation @end @property @protocol @class self super nil YES NO id instancetype "
                   "nonatomic strong weak readonly")
                        .constData(),
                "NSLog NSString NSArray NSDictionary NSObject alloc init", "@interface @implementation @protocol");
        langs[QStringLiteral("csharp")] = c_like(
                "abstract as base bool break byte case catch char checked class const continue decimal default "
                "delegate do double else enum event explicit extern false finally fixed float for foreach goto if "
                "implicit in int interface internal is lock long namespace new null object operator out override "
                "params private protected public readonly ref return sbyte sealed short sizeof stackalloc static "
                "string struct switch this throw true try typeof uint ulong unchecked unsafe ushort using var virtual "
                "void volatile while async await get set value yield record init",
                "Console WriteLine ToString Task List Dictionary Math String",
                "class struct interface enum record namespace void");
        langs[QStringLiteral("java")] = c_like(
                "abstract assert boolean break byte case catch char class const continue default do double else enum "
                "extends final finally float for goto if implements import instanceof int interface long native new "
                "package private protected public return short static strictfp super switch synchronized this throw "
                "throws transient try void volatile while var record true false null",
                "System String Math Integer List ArrayList Map HashMap println", "class interface enum record");
        langs[QStringLiteral("jsp")] = langs[QStringLiteral("java")];
        const char *jsKw
                = "as async await break case catch class const continue debugger default delete do else export extends "
                  "finally for from function get if import in instanceof let new of return set static super switch "
                  "this throw try typeof var void while with yield true false null undefined";
        langs[QStringLiteral("javascript")] = c_like(jsKw,
                                                     "console window document Math JSON Object Array Promise String "
                                                     "Number require module exports parseInt setTimeout",
                                                     "function class");
        langs[QStringLiteral("javascript")].quotes = QStringLiteral("\"'`");
        langs[QStringLiteral("javascript")].calls = true;
        langs[QStringLiteral("jsx")] = langs[QStringLiteral("javascript")];
        langs[QStringLiteral("jsx")].markup = true;
        langs[QStringLiteral("typescript")]
                = c_like((QByteArray(jsKw)
                          + " type interface enum implements declare namespace abstract private public protected "
                            "readonly keyof infer is any string number boolean unknown never void")
                                 .constData(),
                         "console window document Math JSON Object Array Promise String Number",
                         "function class interface type enum");
        langs[QStringLiteral("typescript")].quotes = QStringLiteral("\"'`");
        langs[QStringLiteral("typescript")].calls = true;
        langs[QStringLiteral("go")]
                = c_like("break case chan const continue default defer else fallthrough for func go goto if import "
                         "interface map package range return select struct switch type var bool byte complex64 "
                         "complex128 error float32 float64 int int8 int16 int32 int64 rune string uint uint8 uint16 "
                         "uint32 uint64 uintptr true false iota nil",
                         "append cap close complex copy delete imag len make new panic print println real recover fmt",
                         "func type");
        langs[QStringLiteral("go")].quotes = QStringLiteral("\"'`");
        langs[QStringLiteral("rust")]
                = c_like("as async await break const continue crate dyn else enum extern false fn for if impl in let "
                         "loop match mod move mut pub ref return self Self static struct super trait true type unsafe "
                         "use where while i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64 bool char str "
                         "String Option Result Some None Ok Err Vec Box",
                         "println! print! eprintln! format! vec! panic! assert! assert_eq! write! writeln! todo! "
                         "unimplemented! matches!",
                         "fn struct enum trait impl type mod union");
        langs[QStringLiteral("rust")].calls = true;
        langs[QStringLiteral("kotlin")]
                = c_like("abstract annotation as break by catch class companion const constructor continue crossinline "
                         "data do else enum external false final finally for fun get if import in infix init inline "
                         "inner interface internal is lateinit noinline null object open operator out override package "
                         "private protected public reified return sealed set super suspend this throw true try "
                         "typealias val var vararg when where while Int Long String Boolean Unit Any",
                         "println print listOf mapOf setOf arrayOf require check", "fun class interface object");
        langs[QStringLiteral("scala")]
                = c_like("abstract case catch class def do else extends false final finally for forSome if implicit "
                         "import lazy match new null object override package private protected return sealed super "
                         "this throw trait try true type val var while with yield Int String Unit Boolean",
                         "println print List Map Seq Option Some None", "def class trait object");
        langs[QStringLiteral("swift")] = c_like(
                "associatedtype class deinit enum extension fileprivate func import init inout internal let open "
                "operator private protocol public rethrows static struct subscript typealias var break case continue "
                "default defer do else fallthrough for guard if in repeat return switch where while as catch false is "
                "nil super self Self throw throws true try Int String Bool Double Float Any",
                "print min max abs", "func class struct enum protocol extension");
        langs[QStringLiteral("dart")]
                = c_like("abstract as assert async await break case catch class const continue covariant default "
                         "deferred do dynamic else enum export extends extension external factory false final finally "
                         "for get if implements import in is late library mixin new null on operator part required "
                         "rethrow return set show static super switch sync this throw true try typedef var void while "
                         "with yield int double String bool List Map",
                         "print", "class enum mixin extension typedef");
        langs[QStringLiteral("php")] = c_like(
                "abstract and array as break callable case catch class clone const continue declare default do echo "
                "else elseif empty enddeclare endfor endforeach endif endswitch endwhile extends final finally fn for "
                "foreach function global goto if implements include include_once instanceof insteadof interface isset "
                "list match namespace new or print private protected public readonly require require_once return "
                "static switch throw trait try unset use var while xor yield true false null",
                "strlen count array_map json_encode explode implode", "function class interface trait");
        langs[QStringLiteral("php")].line = QStringList {QStringLiteral("//"), QStringLiteral("#")};
        CodeLang py;
        py.keywords = words(
                "and as assert async await break class continue def del elif else except finally for from global if "
                "import in is lambda nonlocal not or pass raise return try while with yield True False None");
        py.builtins = words("print len range int str float list dict set tuple open enumerate zip map filter sorted "
                            "isinstance super type abs min max sum any all input");
        py.defs = words("def class");
        py.line = hash;
        langs[QStringLiteral("python")] = py;
        CodeLang rb;
        rb.keywords = words("alias and begin break case class def defined? do else elsif end ensure false for if in "
                            "module next nil not or redo rescue retry return self super then true undef unless until "
                            "when while yield require attr_accessor");
        rb.builtins = words("puts print p raise lambda proc");
        rb.defs = words("def class module");
        rb.line = hash;
        langs[QStringLiteral("ruby")] = rb;
        CodeLang pl;
        pl.keywords = words("my our local sub if elsif else unless while until for foreach last next redo return use "
                            "require package and or not eq ne lt gt le ge");
        pl.builtins = words("print printf say push pop shift unshift split join keys values defined");
        pl.defs = words("sub package");
        pl.line = hash;
        langs[QStringLiteral("perl")] = pl;
        CodeLang sh;
        sh.keywords = words("if then else elif fi case esac for while until do done in function select time return "
                            "exit export local readonly declare unset shift break continue");
        sh.builtins = words("echo printf cd pwd ls cat grep sed awk read source eval exec test set trap kill wait "
                            "mkdir rm cp mv chmod sudo");
        sh.defs = words("function");
        sh.line = hash;
        langs[QStringLiteral("bash")] = sh;
        langs[QStringLiteral("shell")] = sh;
        CodeLang ps;
        ps.keywords = words("begin break catch class continue data define do dynamicparam else elseif end exit filter "
                            "finally for foreach from function if in param process return switch throw trap try until "
                            "using var while -eq -ne -gt -lt -ge -le -like -match -and -or -not $true $false $null");
        ps.builtins = words("Write-Host Write-Output Get-Item Get-ChildItem Set-Item New-Object Get-Content "
                            "Set-Content Where-Object ForEach-Object Select-Object");
        ps.defs = words("function class filter");
        ps.line = hash;
        ps.open = QStringLiteral("<#");
        ps.close = QStringLiteral("#>");
        ps.noCase = true;
        langs[QStringLiteral("powershell")] = ps;
        CodeLang dos;
        dos.keywords = words("if else goto for in do call exit not exist errorlevel defined equ neq lss leq gtr geq "
                             "set setlocal endlocal shift");
        dos.builtins = words("echo cd dir copy del md rd ren type cls pause start");
        dos.line = QStringList {QStringLiteral("rem "), QStringLiteral("::")};
        dos.noCase = true;
        dos.quotes = QStringLiteral("\"");
        langs[QStringLiteral("dos")] = dos;
        CodeLang sql;
        sql.keywords = words("select from where and or not insert into values update set delete create table alter "
                             "drop index view join inner left right outer full on as group by order having limit "
                             "offset union all distinct case when then else end is null like in between exists primary "
                             "key foreign references default int integer varchar char text date datetime boolean "
                             "decimal float begin commit rollback transaction with top asc desc");
        sql.builtins = words(
                "count sum avg min max coalesce cast convert now getdate upper lower substring len length round");
        sql.line = QStringList {QStringLiteral("--")};
        sql.open = cOpen;
        sql.close = cClose;
        sql.noCase = true;
        sql.quotes = QStringLiteral("'\"");
        langs[QStringLiteral("sql")] = sql;
        CodeLang kql = sql;
        kql.keywords = words(
                "let where project extend summarize by take top order sort asc desc join union on kind count distinct "
                "render as and or not in has contains startswith endswith between ago now datetime timespan bin");
        kql.line = slash;
        kql.open.clear();
        kql.close.clear();
        kql.noCase = false;
        langs[QStringLiteral("kql")] = kql;
        CodeLang r;
        r.keywords = words("if else repeat while function for in next break TRUE FALSE NULL Inf NaN NA return");
        r.builtins = words("print c list library require paste cat length data.frame matrix apply sapply lapply");
        r.defs = words("function");
        r.line = hash;
        langs[QStringLiteral("r")] = r;
        CodeLang oct;
        oct.keywords = words("break case catch continue do else elseif end end_try_catch endfor endfunction endif "
                             "endwhile for function global if otherwise persistent return switch try until while");
        oct.builtins = words("disp printf zeros ones size length plot sum max min abs");
        oct.defs = words("function");
        oct.line = QStringList {QStringLiteral("%"), QStringLiteral("#")};
        oct.open = QStringLiteral("%{");
        oct.close = QStringLiteral("%}");
        langs[QStringLiteral("octave")] = oct;
        CodeLang lisp;
        lisp.keywords = words("defun defmacro defvar defparameter let let* lambda if cond when unless progn setq setf "
                              "loop do dolist quote and or not t nil");
        lisp.builtins = words("car cdr cons list format print funcall apply mapcar");
        lisp.defs = words("defun defmacro");
        lisp.line = QStringList {QStringLiteral(";")};
        lisp.open = QStringLiteral("#|");
        lisp.close = QStringLiteral("|#");
        lisp.quotes = QStringLiteral("\"");
        langs[QStringLiteral("lisp")] = lisp;
        CodeLang vb;
        vb.keywords = words(
                "addhandler addressof alias and andalso as boolean byref byte byval call case catch cbool cbyte cchar "
                "cdate cdbl cdec char cint class clng cobj const continue csbyte cshort csng cstr ctype cuint culng "
                "cushort date decimal declare default delegate dim directcast do double each else elseif end endif "
                "enum erase error event exit false finally for friend function get gettype global gosub goto handles "
                "if implements imports in inherits integer interface is isnot let lib like long loop me mod module "
                "mustinherit mustoverride mybase myclass namespace narrowing new next not nothing notinheritable "
                "notoverridable object of on operator option optional or orelse overloads overridable overrides "
                "paramarray partial private property protected public raiseevent readonly redim rem removehandler "
                "resume return sbyte select set shadows shared short single static step stop string structure sub "
                "synclock then throw to true try trycast typeof uinteger ulong ushort using variant wend when while "
                "widening with withevents writeonly xor");
        vb.builtins = words("console writeline msgbox");
        vb.defs = words("sub function class module structure");
        vb.line = QStringList {QStringLiteral("'"), QStringLiteral("rem ")};
        vb.noCase = true;
        vb.quotes = QStringLiteral("\"");
        langs[QStringLiteral("vbnet")] = vb;
        langs[QStringLiteral("vbscript")] = vb;
        CodeLang vlog;
        vlog.keywords = words("module endmodule input output inout wire reg logic always always_ff always_comb assign "
                              "begin end if else case endcase for parameter localparam posedge negedge initial integer "
                              "function endfunction task endtask generate endgenerate");
        vlog.line = slash;
        vlog.open = cOpen;
        vlog.close = cClose;
        vlog.defs = words("module function task");
        langs[QStringLiteral("verilog")] = vlog;
        CodeLang vhdl;
        vhdl.keywords = words("library use entity is port in out inout end architecture of begin signal variable "
                              "constant process if then else elsif case when others loop for generate component map "
                              "std_logic std_logic_vector integer boolean downto to and or not xor");
        vhdl.line = QStringList {QStringLiteral("--")};
        vhdl.noCase = true;
        vhdl.quotes = QStringLiteral("\"");
        vhdl.defs = words("entity architecture process component function procedure");
        langs[QStringLiteral("vhdl")] = vhdl;
        CodeLang gql;
        gql.keywords = words("query mutation subscription fragment on type input enum interface union scalar schema "
                             "extend implements directive true false null");
        gql.line = hash;
        gql.defs = words("query mutation subscription fragment type input enum interface union scalar");
        gql.quotes = QStringLiteral("\"");
        langs[QStringLiteral("graphql")] = gql;
        CodeLang docker;
        docker.keywords = words("FROM RUN CMD LABEL MAINTAINER EXPOSE ENV ADD COPY ENTRYPOINT VOLUME USER WORKDIR ARG "
                                "ONBUILD STOPSIGNAL HEALTHCHECK SHELL AS");
        docker.line = hash;
        docker.noCase = true;
        langs[QStringLiteral("dockerfile")] = docker;
        CodeLang http;
        http.keywords = words("GET POST PUT PATCH DELETE HEAD OPTIONS HTTP/1.1 HTTP/2");
        http.quotes.clear();
        langs[QStringLiteral("http")] = http;
        CodeLang yaml;
        yaml.keywords = words("true false null yes no on off");
        yaml.line = hash;
        yaml.jsonKeys = true;
        langs[QStringLiteral("yaml")] = yaml;
        CodeLang json;
        json.jsonKeys = true;
        json.quotes = QStringLiteral("\"");
        langs[QStringLiteral("json")] = json;
        CodeLang xml;
        xml.markup = true;
        xml.open = QStringLiteral("<!--");
        xml.close = QStringLiteral("-->");
        xml.quotes = QStringLiteral("\"'");
        langs[QStringLiteral("xml")] = xml;
        langs[QStringLiteral("html")] = xml;
        CodeLang css;
        css.css = true;
        css.open = cOpen;
        css.close = cClose;
        css.keywords = words("@media @import @font-face @keyframes @supports @charset !important");
        langs[QStringLiteral("css")] = css;
        CodeLang scss = css;
        scss.line = slash;
        scss.keywords.unite(words("@mixin @include @extend @use @forward @if @else @each @for @function @return"));
        langs[QStringLiteral("scss")] = scss;
        CodeLang tex;
        tex.line = QStringList {QStringLiteral("%")};
        tex.quotes.clear();
        langs[QStringLiteral("latex")] = tex;
        CodeLang md;
        md.quotes = QStringLiteral("`");
        langs[QStringLiteral("markdown")] = md;
    }
    auto it = langs.constFind(id);
    return it == langs.constEnd() ? nullptr : &*it;
}

// Teams' "Auto-detect language" (on for a new code block): the language
// the block's words point to most, as highlight.js' highlightAuto picks one
// ("let x = 1; // hi" stays Plain Text; a few lines of Rust become Rust;
// seen on winpc 2026-11-10). Each keyword or built-in scores by how few
// languages share it, so words only one language uses decide; nothing
// changes until one language clearly leads.
QString detectLanguage(const QString &code)
{
    static const QStringList ids
            = {QStringLiteral("bash"),       QStringLiteral("c"),          QStringLiteral("cpp"),
               QStringLiteral("csharp"),     QStringLiteral("css"),        QStringLiteral("dart"),
               QStringLiteral("dockerfile"), QStringLiteral("dos"),        QStringLiteral("go"),
               QStringLiteral("graphql"),    QStringLiteral("java"),       QStringLiteral("javascript"),
               QStringLiteral("json"),       QStringLiteral("kotlin"),     QStringLiteral("lisp"),
               QStringLiteral("objectivec"), QStringLiteral("octave"),     QStringLiteral("perl"),
               QStringLiteral("php"),        QStringLiteral("powershell"), QStringLiteral("python"),
               QStringLiteral("r"),          QStringLiteral("ruby"),       QStringLiteral("rust"),
               QStringLiteral("scala"),      QStringLiteral("scss"),       QStringLiteral("sql"),
               QStringLiteral("swift"),      QStringLiteral("typescript"), QStringLiteral("vbnet"),
               QStringLiteral("verilog"),    QStringLiteral("vhdl"),       QStringLiteral("xml"),
               QStringLiteral("yaml")};
    // word -> how many languages know it; built once (review H-11: it was
    // rebuilt on every keystroke in a code block).
    static const QHash<QString, int> shared = [] {
        QHash<QString, int> h;
        for (const QString &id : ids) {
            const CodeLang *l = codeLang(id);
            for (const QString &w : l->keywords)
                ++h[l->noCase ? w.toLower() : w];
            for (const QString &w : l->builtins)
                ++h[l->noCase ? w.toLower() : w];
        }
        return h;
    }();
    QStringList tokens;
    QString cur;
    for (const QChar ch : code + QLatin1Char(' ')) {
        if (ch.isLetterOrNumber() || ch == QLatin1Char('_') || ch == QLatin1Char('!') || ch == QLatin1Char('@')
            || ch == QLatin1Char('#') || ch == QLatin1Char('$')) {
            cur += ch;
        } else {
            if (!cur.isEmpty())
                tokens << cur;
            cur.clear();
        }
    }
    QString best, second;
    double bestScore = 0, secondScore = 0;
    for (const QString &id : ids) {
        const CodeLang *l = codeLang(id);
        double score = 0;
        for (const QString &t : tokens) {
            const QString k = l->noCase ? t.toLower() : t;
            const bool hit = l->keywords.contains(k) || l->builtins.contains(k)
                    || (l->noCase && (l->keywords.contains(t.toUpper()) || l->keywords.contains(t)));
            if (hit)
                score += 1.0 / qMax(1, shared.value(k, 1));
        }
        // Markup and data formats show by their shape.
        if (l->markup && code.contains(QLatin1String("</")))
            score += 2;
        if (id == u"json" && code.trimmed().startsWith(QLatin1Char('{')) && code.contains(QLatin1String("\":")))
            score += 2;
        if (l->css && code.contains(QLatin1Char('{')) && code.contains(QLatin1Char(':'))
            && code.contains(QLatin1Char(';')) && !code.contains(QLatin1Char('(')))
            score += 1;
        if (score > bestScore) {
            second = best;
            secondScore = bestScore;
            best = id;
            bestScore = score;
        } else if (score > secondScore) {
            second = id;
            secondScore = score;
        }
    }
    return bestScore >= 2.0 && bestScore >= secondScore * 1.5 ? best : QString();
}

class CodeHighlighter : public QSyntaxHighlighter
{
public:
    CodeHighlighter(QTextDocument *doc, QQuickItem *edit)
        : QSyntaxHighlighter(doc)
        , m_edit(edit)
    { }

protected:
    void highlightBlock(const QString &text) override
    {
        setCurrentBlockState(0);
        const QTextBlockFormat bf = currentBlock().blockFormat();
        if (!bf.boolProperty(CodeBlockP))
            return;
        const CodeLang *lang = codeLang(bf.stringProperty(BlockLang));
        if (!lang)
            return;
        const bool dark = m_edit && m_edit->property("color").value<QColor>().lightness() > 128;
        const QColor str(dark ? "#54B054" : "#237B4B"), kw(dark ? "#7F85F5" : "#4F52B2"),
                fn(dark ? "#E37D80" : "#C4314B"), cm(dark ? "#ADADAD" : "#707070");
        auto paint = [&](int from, int len, const QColor &c) {
            QTextCharFormat f = format(from);
            f.setForeground(c);
            setFormat(from, len, f);
        };
        const int n = int(text.size());
        int i = 0;
        // Inside a block comment carried over from the line above.
        if (previousBlockState() == 1 && !lang->close.isEmpty()) {
            const int end = int(text.indexOf(lang->close));
            if (end < 0) {
                paint(0, n, cm);
                setCurrentBlockState(1);
                return;
            }
            paint(0, end + int(lang->close.size()), cm);
            i = end + int(lang->close.size());
        }
        bool nextIsTitle = false;
        bool inTag = false;
        while (i < n) {
            const QChar ch = text.at(i);
            const QStringView rest = QStringView(text).mid(i);
            if (!lang->open.isEmpty() && rest.startsWith(lang->open)) {
                const int end = int(text.indexOf(lang->close, i + lang->open.size()));
                if (end < 0) {
                    paint(i, n - i, cm);
                    setCurrentBlockState(1);
                    return;
                }
                paint(i, end + int(lang->close.size()) - i, cm);
                i = end + int(lang->close.size());
                continue;
            }
            bool lineComment = false;
            for (const QString &l : lang->line) {
                // "#" opens a comment only at a word boundary ("a#b" isn't).
                if (rest.startsWith(l, lang->noCase ? Qt::CaseInsensitive : Qt::CaseSensitive)
                    && (l.size() > 1 || i == 0 || !text.at(i - 1).isLetterOrNumber())) {
                    lineComment = true;
                    break;
                }
            }
            if (lineComment && !inTag) {
                paint(i, n - i, cm);
                return;
            }
            if (lang->quotes.contains(ch)) {
                int j = i + 1;
                while (j < n && text.at(j) != ch) {
                    if (text.at(j) == QLatin1Char('\\'))
                        ++j;
                    ++j;
                }
                const int end = qMin(j + 1, n);
                // A JSON / YAML key ("key":) is an attribute.
                int k = end;
                while (k < n && text.at(k).isSpace())
                    ++k;
                const bool key = lang->jsonKeys && k < n && text.at(k) == QLatin1Char(':');
                paint(i, end - i, key ? fn : str);
                i = end;
                continue;
            }
            if (lang->markup && ch == QLatin1Char('<')) {
                int j = i + 1;
                if (j < n
                    && (text.at(j) == QLatin1Char('/') || text.at(j) == QLatin1Char('?')
                        || text.at(j) == QLatin1Char('!')))
                    ++j;
                const int start = j;
                while (j < n
                       && (text.at(j).isLetterOrNumber() || text.at(j) == QLatin1Char('-')
                           || text.at(j) == QLatin1Char(':') || text.at(j) == QLatin1Char('.')))
                    ++j;
                if (j > start) {
                    paint(start, j - start, kw);
                    inTag = true;
                    i = j;
                    continue;
                }
            }
            if (inTag && ch == QLatin1Char('>')) {
                inTag = false;
                ++i;
                continue;
            }
            if (ch.isDigit()
                && (i == 0 || !(text.at(i - 1).isLetterOrNumber() || text.at(i - 1) == QLatin1Char('_')))) {
                int j = i + 1;
                while (j < n
                       && (text.at(j).isLetterOrNumber() || text.at(j) == QLatin1Char('.')
                           || text.at(j) == QLatin1Char('_')))
                    ++j;
                paint(i, j - i, str);
                i = j;
                continue;
            }
            const bool wordStart = ch.isLetter() || ch == QLatin1Char('_') || ch == QLatin1Char('$')
                    || ch == QLatin1Char('@') || ch == QLatin1Char('#') || ch == QLatin1Char('-');
            if (wordStart && (ch != QLatin1Char('-') || lang->noCase)) {
                int j = i + 1;
                // Hyphens join words in CSS, markup and case-blind languages
                // (font-size, data-id, Write-Host, -eq).
                while (j < n
                       && (text.at(j).isLetterOrNumber() || text.at(j) == QLatin1Char('_')
                           || (text.at(j) == QLatin1Char('-') && (lang->css || lang->markup || lang->noCase))))
                    ++j;
                // Rust's macros and Ruby's predicates end in "!" / "?".
                if (j < n && (text.at(j) == QLatin1Char('!') || text.at(j) == QLatin1Char('?'))
                    && (lang->builtins.contains(text.mid(i, j - i + 1))
                        || lang->keywords.contains(text.mid(i, j - i + 1))))
                    ++j;
                const QString w = text.mid(i, j - i);
                const QString key = lang->noCase ? w.toLower() : w;
                auto has = [&](const QSet<QString> &set) {
                    return set.contains(key) || (lang->noCase && set.contains(w.toUpper())) || set.contains(w);
                };
                // Some kinds share a colour; the order of the tests decides
                // which kind a word is. NOLINTNEXTLINE(bugprone-branch-clone)
                if (inTag) {
                    paint(i, j - i, fn); // an attribute
                } else if (lang->css) {
                    int k = j;
                    while (k < n && text.at(k).isSpace())
                        ++k;
                    if (has(lang->keywords))
                        paint(i, j - i, kw);
                    else if (k < n && text.at(k) == QLatin1Char(':') && text.indexOf(QLatin1Char('{')) < 0)
                        paint(i, j - i, fn); // a property
                } else if (nextIsTitle) {
                    paint(i, j - i, fn);
                    nextIsTitle = false;
                } else if (has(lang->keywords)) {
                    paint(i, j - i, kw);
                    nextIsTitle = has(lang->defs);
                } else if (has(lang->builtins) || (lang->calls && j < n && text.at(j) == QLatin1Char('('))) {
                    paint(i, j - i, fn); // a built-in, or a call
                } else if (lang->jsonKeys) {
                    int k = j;
                    while (k < n && text.at(k).isSpace())
                        ++k;
                    if (k < n && text.at(k) == QLatin1Char(':'))
                        paint(i, j - i, fn);
                }
                i = j;
                continue;
            }
            ++i;
        }
    }

private:
    QPointer<QQuickItem> m_edit;
};

QTextDocument *documentOf(void *helper)
{
    auto *item = static_cast<QQuickItem *>(helper);
    QQuickItem *edit = item ? item->parentItem() : nullptr;
    if (!edit)
        return nullptr;
    auto *qdoc = edit->property("textDocument").value<QQuickTextDocument *>();
    QTextDocument *doc = qdoc ? qdoc->textDocument() : nullptr;
    // Code blocks are coloured as Teams' compose colours them.
    if (doc && !doc->findChild<QSyntaxHighlighter *>(QString(), Qt::FindDirectChildrenOnly))
        new CodeHighlighter(doc, edit);
    return doc;
}

// A code block's language as it may go into the message and the JSON
// handed to QML: Teams' names are letters, digits and + # . _ - (cpp,
// csharp, objective-c, ...). Anything else (a draft or an imported
// message's class="language-...") is plain text.
QString codeLanguage(const QString &lang)
{
    if (lang.isEmpty() || lang.size() > 32)
        return QStringLiteral("plaintext");
    for (const QChar c : lang) {
        const char16_t u = c.unicode();
        const bool ok = (u >= u'a' && u <= u'z') || (u >= u'A' && u <= u'Z') || (u >= u'0' && u <= u'9') || u == u'+'
                || u == u'#' || u == u'.' || u == u'_' || u == u'-';
        if (!ok)
            return QStringLiteral("plaintext");
    }
    return lang;
}

// Text and attribute values (always double-quoted) as HTML: & < > " as
// entities, the one rule OST escapes by (theme.esc in QML, html_safe in
// Rust). Every piece of text or attribute this file writes goes through it.
QString escaped(const QString &s)
{
    return s.toHtmlEscaped();
}

char *dup(const QString &s)
{
    const QByteArray b = s.toUtf8();
    char *out = static_cast<char *>(std::malloc(b.size() + 1));
    if (!out)
        return nullptr;
    std::memcpy(out, b.constData(), b.size() + 1);
    return out;
}

// The selection a..b; empty, the word under it (as Word applies a format
// to the word the cursor is in).
QTextCursor selection(QTextDocument *doc, int a, int b)
{
    QTextCursor c(doc);
    c.setPosition(qBound(0, a, doc->characterCount() - 1));
    c.setPosition(qBound(0, b, doc->characterCount() - 1), QTextCursor::KeepAnchor);
    if (!c.hasSelection())
        c.select(QTextCursor::WordUnderCursor);
    return c;
}

QString colorHex(const QColor &c)
{
    return c.name(QColor::HexRgb).toUpper();
}

// One run of text with its character format, as clean inline HTML.
QString fragmentHtml(const QTextFragment &frag, bool plain = false)
{
    const QTextCharFormat f = frag.charFormat();
    if (f.isImageFormat()) {
        const QTextImageFormat img = f.toImageFormat();
        QString s = QStringLiteral("<img src=\"%1\"").arg(escaped(img.name()));
        if (img.width() > 0)
            s += QStringLiteral(" width=\"%1\"").arg(qRound(img.width()));
        if (img.height() > 0)
            s += QStringLiteral(" height=\"%1\"").arg(qRound(img.height()));
        return s + QStringLiteral(">");
    }
    QString text = escaped(frag.text());
    text.replace(QChar::LineSeparator, QStringLiteral("<br>"));
    text.replace(QChar(0x00A0), QStringLiteral("&nbsp;"));
    // A heading's own size and weight aren't text formats.
    const bool heading = f.boolProperty(HeadingWeight);
    if (f.boolProperty(InlineCode))
        text = QStringLiteral("<code>") + text + QStringLiteral("</code>");
    QStringList style;
    if (f.hasProperty(QTextFormat::BackgroundBrush) && f.background().style() != Qt::NoBrush
        && !f.boolProperty(InlineCode))
        style << QStringLiteral("background-color:") + colorHex(f.background().color());
    if (f.hasProperty(QTextFormat::ForegroundBrush) && f.foreground().style() != Qt::NoBrush && !f.isAnchor())
        style << QStringLiteral("color:") + colorHex(f.foreground().color());
    if (f.hasProperty(QTextFormat::FontPixelSize) && !heading && !plain)
        style << QStringLiteral("font-size:%1px").arg(f.intProperty(QTextFormat::FontPixelSize));
    if (!style.isEmpty())
        text = QStringLiteral("<span style=\"%1\">").arg(style.join(QStringLiteral("; "))) + text
                + QStringLiteral("</span>");
    if (f.fontStrikeOut())
        text = QStringLiteral("<s>") + text + QStringLiteral("</s>");
    if (f.fontUnderline() && !f.isAnchor())
        text = QStringLiteral("<u>") + text + QStringLiteral("</u>");
    if (f.fontItalic())
        text = QStringLiteral("<i>") + text + QStringLiteral("</i>");
    if (f.fontWeight() >= QFont::DemiBold && !heading)
        text = QStringLiteral("<b>") + text + QStringLiteral("</b>");
    if (f.isAnchor() && !f.anchorHref().isEmpty())
        text = QStringLiteral("<a href=\"%1\">").arg(escaped(f.anchorHref())) + text + QStringLiteral("</a>");
    return text;
}

QString blockInline(const QTextBlock &block)
{
    QString s;
    for (auto it = block.begin(); !it.atEnd(); ++it)
        if (it.fragment().isValid())
            s += fragmentHtml(it.fragment());
    return s;
}

QString blockHtml(const QTextBlock &block)
{
    const QTextBlockFormat bf = block.blockFormat();
    if (bf.boolProperty(RuleBlock))
        return QStringLiteral("<hr>");
    QString inner = blockInline(block);
    if (inner.isEmpty())
        inner = QStringLiteral("&nbsp;");
    const int h = bf.headingLevel();
    if (h >= 1 && h <= 3)
        return QStringLiteral("<h%1>%2</h%1>").arg(h).arg(inner);
    if (bf.indent() > 0)
        return QStringLiteral("<p style=\"margin-left:%1px\">%2</p>").arg(bf.indent() * 40).arg(inner);
    return QStringLiteral("<p>") + inner + QStringLiteral("</p>");
}

// Edit each run of start..end that has one format, as itself: `edit`
// changes a copy of the run's format, which is then set on the run
// (`edit` returns false to leave the run as it is). The same as editing
// each character on its own (so each keeps its other formats), but one
// call per run instead of one per UTF-16 code unit, so a long text
// formats at once and an emoji's surrogate pair is never split. A block's
// separator (between paragraphs, table cells) is a run of its own, as it
// was a character of its own.
template<typename Edit>
void eachRun(QTextDocument *doc, int start, int end, Edit &&edit)
{
    // Every run first: setting formats merges and splits fragments, but
    // never moves a position.
    QList<std::pair<int, int>> runs;
    for (QTextBlock blk = doc->findBlock(start); blk.isValid() && blk.position() < end; blk = blk.next()) {
        for (auto it = blk.begin(); !it.atEnd(); ++it) {
            const QTextFragment fr = it.fragment();
            if (!fr.isValid())
                continue;
            const int s = qMax(start, fr.position()), e = qMin(end, fr.position() + fr.length());
            if (s < e)
                runs.append({s, e});
        }
        const int separator = blk.position() + blk.length() - 1;
        if (separator >= start && separator < end)
            runs.append({separator, separator + 1});
    }
    QTextCursor run(doc);
    for (const auto &[s, e] : runs) {
        run.setPosition(s);
        run.setPosition(e, QTextCursor::KeepAnchor);
        // (A selection's format is its last character's: the run's.)
        QTextCharFormat cf = run.charFormat();
        if (edit(cf))
            run.setCharFormat(cf);
    }
}

// Teams' rich style sizes on the selected text: Heading 1 18 light, 2 14
// bold, 3 12 bold; 0 back to Paragraph.
void headingChars(QTextDocument *doc, QTextCursor &whole, int level)
{
    QTextCharFormat hf;
    if (level == 1) {
        hf.setProperty(QTextFormat::FontPixelSize, 18);
        hf.setFontWeight(QFont::Light);
    } else if (level == 2) {
        hf.setProperty(QTextFormat::FontPixelSize, 14);
        hf.setFontWeight(QFont::Bold);
    } else if (level == 3) {
        hf.setProperty(QTextFormat::FontPixelSize, 12);
        hf.setFontWeight(QFont::Bold);
    } else {
        hf.setFontWeight(QFont::Normal);
    }
    // The heading's own weight isn't bold text.
    hf.setProperty(HeadingWeight, level >= 1);
    if (level == 0)
        hf.clearProperty(QTextFormat::FontPixelSize);
    whole.mergeCharFormat(hf);
    if (level == 0) {
        eachRun(doc, whole.selectionStart(), whole.selectionEnd(), [](QTextCharFormat &cf) {
            cf.clearProperty(QTextFormat::FontPixelSize);
            cf.clearProperty(HeadingWeight);
            return true;
        });
    }
}

// Teams' compose table (CKEditor's, measured on winpc): collapsed 0.67 px
// #616161 borders, the box's full width, cells padded 0 5.
void styleTable(QTextTable *t)
{
    QTextTableFormat tf = t->format();
    // 0.67 CSS px, but at least one device pixel, as a browser draws it (a
    // thinner line can fall between pixel rows and vanish).
    const qreal dpr = QGuiApplication::primaryScreen() ? QGuiApplication::primaryScreen()->devicePixelRatio() : 1.0;
    tf.setBorder(qMax<qreal>(0.67, 1.0 / dpr));
    tf.setBorderBrush(QColor(0x61, 0x61, 0x61));
    tf.setBorderStyle(QTextFrameFormat::BorderStyle_Solid);
    tf.setBorderCollapse(true);
    tf.setCellSpacing(0);
    tf.setCellPadding(0);
    tf.setMargin(0);
    tf.setWidth(QTextLength(QTextLength::PercentageLength, 100));
    t->setFormat(tf);
    for (int r = 0; r < t->rows(); ++r)
        for (int col = 0; col < t->columns(); ++col) {
            QTextTableCell cell = t->cellAt(r, col);
            QTextTableCellFormat cf = cell.format().toTableCellFormat();
            cf.setLeftPadding(5);
            cf.setRightPadding(5);
            cf.setTopPadding(0);
            cf.setBottomPadding(0);
            cf.setVerticalAlignment(QTextCharFormat::AlignMiddle);
            cell.setFormat(cf);
        }
}

bool numberedList(const QTextList *l)
{
    return l->format().style() <= QTextListFormat::ListDecimal;
}

// Lists as Teams' editor writes them (TASK-1171): a list inside a list item
// is inside that <li>, one QTextList is one <ul>/<ol>, and an <ol> keeps its
// numbering (its start; one taken up again after a paragraph goes on from
// where it was). A list's depth is its format's indent, as Qt's HTML import
// and the importer set it (1 at the top).
struct ListWriter
{
    QString &out;
    struct Open
    {
        QTextList *list;
        int depth;
    };
    QList<Open> open;

    static bool numbered(QTextList *l) { return numberedList(l); }
    void closeTop()
    {
        out += numbered(open.last().list) ? QStringLiteral("</li></ol>") : QStringLiteral("</li></ul>");
        open.removeLast();
    }
    void closeAll()
    {
        while (!open.isEmpty())
            closeTop();
    }
    void item(const QTextBlock &block, QTextList *list)
    {
        const int depth = qMax(1, list->format().indent());
        while (!open.isEmpty() && open.last().depth > depth)
            closeTop();
        if (!open.isEmpty() && open.last().depth == depth && open.last().list != list)
            closeTop();
        if (!open.isEmpty() && open.last().list == list) {
            out += QStringLiteral("</li>");
        } else {
            if (!numbered(list)) {
                out += QStringLiteral("<ul>");
            } else {
                // (0 is a start of its own; Qt's formats have 1 when none was given.)
                const int first = list->format().start();
                const int n = (first < 0 ? 1 : first) + qMax(0, list->itemNumber(block));
                out += n != 1 ? QStringLiteral("<ol start=\"%1\">").arg(n) : QStringLiteral("<ol>");
            }
            open.append({list, depth});
        }
        out += QStringLiteral("<li>") + blockInline(block);
    }
};

// A table as Teams' editor sends it: <table><tbody><tr><td><p>…</p></td>…
// (Teams' editor also puts CRLF between block tags; OST's messages leave
// those out everywhere, and Teams draws both alike).
QString tableHtml(QTextTable *t)
{
    const QString nl;
    QString out = QStringLiteral("<table>") + nl + QStringLiteral("<tbody>") + nl;
    for (int r = 0; r < t->rows(); ++r) {
        out += QStringLiteral("<tr>") + nl;
        for (int col = 0; col < t->columns(); ++col) {
            const QTextTableCell cell = t->cellAt(r, col);
            if (cell.row() != r || cell.column() != col)
                continue;
            out += QStringLiteral("<td>") + nl;
            QTextDocument *doc = t->document();
            // (A list in a cell stays a list.)
            ListWriter lists {out, {}};
            for (QTextBlock b = doc->findBlock(cell.firstPosition());
                 b.isValid() && b.position() <= cell.lastPosition(); b = b.next()) {
                if (QTextList *l = b.textList()) {
                    lists.item(b, l);
                    continue;
                }
                lists.closeAll();
                out += blockHtml(b) + nl;
            }
            lists.closeAll();
            out += QStringLiteral("</td>") + nl;
        }
        out += QStringLiteral("</tr>") + nl;
    }
    return out + QStringLiteral("</tbody>") + nl + QStringLiteral("</table>");
}

// The document's blocks: lists grouped, quote runs as <blockquote>, code
// runs as Teams' code block, tables as Teams' table.
QString documentHtml(QTextDocument *doc)
{
    QString out;
    ListWriter lists {out, {}};
    bool inQuote = false;
    auto closeList = [&]() { lists.closeAll(); };
    for (QTextBlock block = doc->begin(); block.isValid(); block = block.next()) {
        if (QTextTable *t = QTextCursor(block).currentTable()) {
            closeList();
            if (inQuote) {
                out += QStringLiteral("</blockquote>");
                inQuote = false;
            }
            out += tableHtml(t);
            // On from the table's last cell (the loop steps past it).
            block = doc->findBlock(t->lastPosition());
            continue;
        }
        const QTextBlockFormat bf = block.blockFormat();
        if (bf.boolProperty(CodeBlockP)) {
            closeList();
            if (inQuote) {
                out += QStringLiteral("</blockquote>");
                inQuote = false;
            }
            QStringList lines;
            const QString lang = codeLanguage(bf.stringProperty(BlockLang));
            for (; block.isValid() && block.blockFormat().boolProperty(CodeBlockP); block = block.next())
                lines << escaped(block.text());
            const QString id = QStringLiteral("codeBlockEditor-") + QUuid::createUuid().toString(QUuid::WithoutBraces);
            out += QStringLiteral("<p itemtype=\"http://schema.skype.com/CodeBlockEditor\" id=\"%1\">&nbsp;</p>"
                                  "<pre class=\"language-%2\" itemid=\"%1\"><code>%3</code></pre>")
                           .arg(id, lang, lines.join(QStringLiteral("\n")));
            if (!block.isValid())
                break;
            // The block after the code is taken on its own turn (a table
            // there starts the table, not a paragraph of its first cell).
            block = block.previous();
            continue;
        }
        const bool q = block.blockFormat().boolProperty(QuoteBlock);
        if (q != inQuote) {
            closeList();
            out += q ? QStringLiteral("<blockquote>") : QStringLiteral("</blockquote>");
            inQuote = q;
        }
        if (QTextList *list = block.textList()) {
            lists.item(block, list);
            continue;
        }
        closeList();
        out += blockHtml(block);
    }
    closeList();
    if (inQuote)
        out += QStringLiteral("</blockquote>");
    return out;
}

// Inline code comes in as text in the font family compose_blocks.rs and
// html_text.mjs mark it with, and becomes the editor's own again.
bool markedInlineCode(const QTextCharFormat &f)
{
    return f.fontFamilies().toStringList().contains(QStringLiteral("ost-inline-code"));
}

void makeInlineCode(QTextCharFormat &f)
{
    f.setProperty(InlineCode, true);
    f.setFontFamilies({QString::fromLatin1(Mono)});
    f.setBackground(Qt::white);
}

// A draft coming back: compose_blocks' JSON (teams-cli, read from this
// file's own export) built into the document with the marks, list, table
// and character formats the formatting bar gives them.
struct Importer
{
    QTextDocument *doc;
    QColor mention;
    QHash<int, QTextList *> lists;

    // Inline HTML at the cursor; Qt reads b/i/u/s, spans, links and
    // pictures, then inline code and links become the editor's own again.
    void inlineHtml(QTextCursor &cur, const QString &html)
    {
        if (html.isEmpty())
            return;
        const int start = cur.position();
        cur.insertHtml(html);
        const int end = cur.position();
        QList<QPair<QPair<int, int>, QTextCharFormat>> fixes;
        for (QTextBlock b = doc->findBlock(start); b.isValid() && b.position() < end; b = b.next()) {
            for (auto it = b.begin(); !it.atEnd(); ++it) {
                const QTextFragment frag = it.fragment();
                const int a = qMax(start, frag.position()), z = qMin(end, frag.position() + frag.length());
                if (a >= z)
                    continue;
                QTextCharFormat f = frag.charFormat();
                bool changed = false;
                if (markedInlineCode(f)) {
                    makeInlineCode(f);
                    changed = true;
                }
                if (f.isAnchor()) {
                    f.setForeground(f.anchorHref().startsWith(QStringLiteral("mention")) ? mention : linkColor());
                    f.setFontUnderline(false);
                    changed = true;
                }
                if (changed)
                    fixes.append({{a, z}, f});
            }
        }
        QTextCursor run(doc);
        for (const auto &fix : fixes) {
            run.setPosition(fix.first.first);
            run.setPosition(fix.first.second, QTextCursor::KeepAnchor);
            run.setCharFormat(fix.second);
        }
        cur.setPosition(end);
        // What's typed next starts plain.
        cur.setCharFormat(QTextCharFormat());
    }

    void table(QTextCursor &cur, bool &fresh, const QJsonObject &b)
    {
        const QJsonArray rows = b.value(QStringLiteral("rows")).toArray();
        int cols = 0;
        for (const auto &r : rows)
            cols = qMax(cols, int(r.toArray().size()));
        if (rows.isEmpty() || cols == 0)
            return;
        QTextTable *t = cur.insertTable(int(rows.size()), cols, QTextTableFormat());
        for (int r = 0; r < rows.size(); ++r) {
            const QJsonArray cells = rows.at(r).toArray();
            for (int c = 0; c < cells.size() && c < cols; ++c) {
                QTextCursor cc = t->cellAt(r, c).firstCursorPosition();
                bool cellFresh = true;
                blocks(cc, cellFresh, cells.at(c).toArray());
            }
        }
        styleTable(t);
        // On in the paragraph Qt keeps after a table.
        const QTextBlock after = doc->findBlock(t->lastPosition()).next();
        if (after.isValid()) {
            cur = QTextCursor(after);
            fresh = true;
        } else {
            cur.movePosition(QTextCursor::End);
            fresh = false;
        }
    }

    void blocks(QTextCursor &cur, bool &fresh, const QJsonArray &list)
    {
        for (const auto &v : list) {
            const QJsonObject b = v.toObject();
            const QString kind = b.value(QStringLiteral("kind")).toString();
            if (kind == u"table") {
                table(cur, fresh, b);
                continue;
            }
            if (!fresh)
                cur.insertBlock(QTextBlockFormat(), QTextCharFormat());
            fresh = false;
            QTextBlockFormat bf;
            if (b.value(QStringLiteral("quote")).toBool())
                bf.setProperty(QuoteBlock, true);
            const int level = b.value(QStringLiteral("level")).toInt();
            QTextCharFormat mono;
            if (kind == u"p") {
                bf.setIndent(b.value(QStringLiteral("indent")).toInt());
            } else if (kind == u"h") {
                bf.setHeadingLevel(level);
            } else if (kind == u"hr") {
                bf.setProperty(RuleBlock, true);
                bf.setProperty(QTextFormat::BlockTrailingHorizontalRulerWidth,
                               QTextLength(QTextLength::PercentageLength, 100));
            } else if (kind == u"code") {
                bf.setProperty(CodeBlockP, true);
                bf.setProperty(BlockLang, codeLanguage(b.value(QStringLiteral("lang")).toString()));
                mono.setFontFamilies({QString::fromLatin1(Mono)});
                mono.setProperty(QTextFormat::FontPixelSize, 14);
            }
            cur.setBlockFormat(bf);
            cur.setBlockCharFormat(mono);
            cur.setCharFormat(mono);
            const int start = cur.position();
            if (kind == u"code")
                cur.insertText(b.value(QStringLiteral("text")).toString(), mono);
            else if (kind != u"hr")
                inlineHtml(cur, b.value(QStringLiteral("html")).toString());
            // The block's format is ours, whatever Qt's HTML brought.
            cur.setBlockFormat(bf);
            if (kind == u"li") {
                const int id = b.value(QStringLiteral("list_id")).toInt();
                if (QTextList *l = lists.value(id)) {
                    l->add(cur.block());
                } else {
                    QTextListFormat lf;
                    const bool ol = b.value(QStringLiteral("list")).toString() == u"ol";
                    // A list inside a list item one step in, its marker as
                    // Qt draws that depth; an <ol>'s start kept (TASK-1171).
                    const int depth = 1 + b.value(QStringLiteral("indent")).toInt();
                    lf.setIndent(depth);
                    lf.setStyle(ol                   ? QTextListFormat::ListDecimal
                                        : depth == 2 ? QTextListFormat::ListCircle
                                        : depth >= 3 ? QTextListFormat::ListSquare
                                                     : QTextListFormat::ListDisc);
                    if (ol)
                        lf.setStart(b.value(QStringLiteral("start")).toInt(1));
                    lists.insert(id, cur.createList(lf));
                }
            } else if (kind == u"h" && level >= 1 && level <= 3) {
                QTextCursor whole(doc);
                whole.setPosition(start);
                whole.setPosition(cur.position(), QTextCursor::KeepAnchor);
                headingChars(doc, whole, level);
            }
        }
    }

    // Auto-detect language stays on for a code block whose language is
    // the one its words point to (the export doesn't say).
    void codeAuto()
    {
        for (QTextBlock b = doc->begin(); b.isValid();) {
            if (!b.blockFormat().boolProperty(CodeBlockP)) {
                b = b.next();
                continue;
            }
            const QTextBlock first = b;
            const QString lang = b.blockFormat().stringProperty(BlockLang);
            QStringList text;
            for (; b.isValid() && b.blockFormat().boolProperty(CodeBlockP); b = b.next())
                text << b.text();
            const QString found = detectLanguage(text.join(QLatin1Char('\n')));
            const bool autoLang = found.isEmpty() ? lang == u"plaintext" : found == lang;
            for (QTextBlock l = first; l.isValid() && l.blockFormat().boolProperty(CodeBlockP); l = l.next()) {
                QTextBlockFormat lf = l.blockFormat();
                lf.setProperty(CodeAuto, autoLang);
                QTextCursor(l).setBlockFormat(lf);
            }
        }
    }
};

// Qt's HTML import (an edit's setHtml) starts what follows a table in a
// block of its own and leaves the empty one insertTable() made after the
// table: one more empty line at each edit (TASK-1180). It goes, from the
// tables put in at a..b, unless Qt needs it there: before another table and
// at the end of the document or of a cell, where it is the only place to
// type. Only that block has no text at all and follows a table directly; an
// empty line of the message holds a no-break space, as Teams sends it, and
// one that was in the box already starts at b.
void dropTableGaps(QTextCursor &c, QTextDocument *doc, int a, int b)
{
    // Qt marks a table's end with U+FDD1, and with U+FDD0 where another
    // table or cell begins.
    const QChar tableEnd(0xfdd1);
    for (QTextBlock blk = doc->findBlock(a); blk.isValid() && blk.position() < b; blk = blk.next()) {
        const int at = blk.position();
        const QTextBlock next = blk.next();
        if (blk.length() != 1 || at == 0 || doc->characterAt(at - 1) != tableEnd
            || doc->characterAt(at) != QChar::ParagraphSeparator || !next.isValid() || blk.textList())
            continue;
        c.setPosition(at);
        c.deleteChar();
        // What follows moved back by the deleted block; so does the end of
        // what was put in, or the loop would go on into the text after it
        // (a message given back in front of what was typed).
        --b;
        blk = c.block();
    }
}

// Qt's HTML import keeps a <blockquote> as its first block's quote level
// (QTextFormat::BlockQuoteLevel) and as the margins of every block in it
// (40 px each side a level; the level isn't on the second paragraph on), but
// the box's quote is its own mark, which its export and its quote look go
// by: an edited message went out without its quotes (TASK-1255). Each block
// put in at a..b with a quote level becomes the box's quote, as the Quote
// button makes one, and so do the blocks right after it with the margins of
// a quote level met since (both sides, as no other block Qt makes has them).
// The box has one quote level: a quote inside one becomes part of it, and
// quotes right after each other become one, as a draft's do. True if there
// was one.
bool markImportedQuotes(QTextCursor &c, QTextDocument *doc, int a, int b)
{
    bool any = false;
    // The margins of the quote levels met since this run of quoted blocks
    // began (a quote inside a quote has its own; a line of the outer one
    // after it has the outer one's again).
    QList<QPair<qreal, qreal>> run;
    for (QTextBlock blk = doc->findBlock(a); blk.isValid() && blk.position() < b; blk = blk.next()) {
        QTextBlockFormat bf = blk.blockFormat();
        const QPair<qreal, qreal> margins(bf.leftMargin(), bf.rightMargin());
        if (bf.intProperty(QTextFormat::BlockQuoteLevel) > 0) {
            if (margins.first > 0 && margins.second > 0 && !run.contains(margins))
                run.append(margins);
        } else if (!run.contains(margins)) {
            run.clear();
            continue;
        }
        bf.clearProperty(QTextFormat::BlockQuoteLevel);
        bf.setProperty(QuoteBlock, true);
        c.setPosition(blk.position());
        c.setBlockFormat(bf);
        any = true;
    }
    return any;
}

// The language of the code block a line's text is marked for
// (html_text.mjs's forEditBox), or a null string. A line with a picture has
// none: a line of code is only text, and the picture would go.
QString markedCode(const QTextBlock &blk, bool &picture)
{
    QString lang;
    for (auto it = blk.begin(); !it.atEnd(); ++it) {
        const QTextCharFormat f = it.fragment().charFormat();
        picture = picture || f.isImageFormat();
        for (const QString &family : f.fontFamilies().toStringList())
            if (family.startsWith(u"ost-code-"))
                lang = family.mid(9);
    }
    return lang;
}

// A message Qt's HTML import put in at a..b keeps a heading only as Qt's
// own look, and a horizontal line and code not as the box's, which its
// export goes by: an edited message went out with paragraphs for them
// (TASK-1437). They become what the formatting bar makes. True if there was
// a code block (its lines' margins are normalize()'s).
bool markImportedFormats(QTextCursor &c, QTextDocument *doc, int a, int b)
{
    // The lines of one <pre>: a run of blocks that don't wrap, empty ones too.
    QList<QTextBlock> pre;
    QString lang;
    bool picture = false, any = false;
    auto endPre = [&]() {
        for (const QTextBlock &line : std::as_const(pre)) {
            if (lang.isNull() || picture)
                break;
            QTextBlockFormat bf;
            bf.setProperty(CodeBlockP, true);
            bf.setProperty(BlockLang, codeLanguage(lang));
            QTextCharFormat mono;
            mono.setFontFamilies({QString::fromLatin1(Mono)});
            mono.setProperty(QTextFormat::FontPixelSize, 14);
            c.setPosition(line.position());
            c.setBlockFormat(bf);
            c.setBlockCharFormat(mono);
            c.movePosition(QTextCursor::EndOfBlock, QTextCursor::KeepAnchor);
            c.setCharFormat(mono);
            any = true;
        }
        pre.clear();
        lang = QString();
        picture = false;
    };
    for (QTextBlock blk = doc->findBlock(a); blk.isValid() && blk.position() < b; blk = blk.next()) {
        QTextBlockFormat bf = blk.blockFormat();
        if (bf.nonBreakableLines()) {
            const QString of = markedCode(blk, picture);
            if (!of.isNull())
                lang = of;
            pre.append(blk);
            continue;
        }
        endPre();
        const int from = qMax(a, blk.position()), to = qMin(b, blk.position() + blk.length() - 1);
        if (bf.hasProperty(QTextFormat::BlockTrailingHorizontalRulerWidth) && !bf.boolProperty(RuleBlock)) {
            bf.setProperty(RuleBlock, true);
            c.setPosition(blk.position());
            c.setBlockFormat(bf);
        } else if (const int level = bf.headingLevel(); level >= 1 && level <= 3 && from < to) {
            c.setPosition(from);
            c.setPosition(to, QTextCursor::KeepAnchor);
            headingChars(doc, c, level);
            eachRun(doc, from, to, [](QTextCharFormat &f) {
                f.clearProperty(QTextFormat::FontSizeAdjustment);
                return true;
            });
        }
        eachRun(doc, from, to, [](QTextCharFormat &f) {
            if (f.isImageFormat() || !markedInlineCode(f))
                return false;
            makeInlineCode(f);
            return true;
        });
    }
    endPre();
    return any;
}

// HTML Qt's import just put in at a..b, as the box's own: its quotes the
// box's (with the quote look's margins for Qt's 40 px; no position moves),
// then the empty lines Qt adds after tables gone. One undo takes this back
// with the import.
void fixImported(QTextDocument *doc, int a, int b)
{
    QTextCursor c(doc);
    c.joinPreviousEditBlock();
    const bool quotes = markImportedQuotes(c, doc, a, b);
    if (markImportedFormats(c, doc, a, b) || quotes)
        normalize(doc);
    dropTableGaps(c, doc, a, b);
    c.endEditBlock();
}

// List items one by one (TASK-1173), as Teams' editor (CKEditor) moves them.
// Whether two paragraphs stand in the same stretch of list items: both in a
// list, both in the same table cell (or outside any) and in the same quote.
bool sameListRun(const QTextBlock &a, const QTextBlock &b)
{
    if (!a.isValid() || !b.isValid() || !a.textList() || !b.textList())
        return false;
    if (a.blockFormat().boolProperty(QuoteBlock) != b.blockFormat().boolProperty(QuoteBlock))
        return false;
    QTextTable *t = QTextCursor(a).currentTable();
    return t == QTextCursor(b).currentTable() && (!t || t->cellAt(a.position()) == t->cellAt(b.position()));
}

int listDepth(const QTextBlock &block)
{
    const QTextList *l = block.textList();
    return l ? qMax(1, l->format().indent()) : 0;
}

// Whether an item has one before it that it can be nested under: at its own
// level (deeper ones between don't count) and of its kind.
bool hasItemBefore(const QTextBlock &block)
{
    const int depth = listDepth(block);
    if (!depth)
        return false;
    for (QTextBlock b = block.previous(); sameListRun(b, block); b = b.previous()) {
        const int d = listDepth(b);
        if (d == depth)
            return numberedList(b.textList()) == numberedList(block.textList());
        if (d < depth)
            break;
    }
    return false;
}

// The items from..to (and the ones nested under them) one level in or out;
// out of the top level an item becomes a plain paragraph. A moved item joins
// the list before it at its new level and takes that one's kind; the lists
// nested under it only go along: each stays a list of its own, with its kind,
// its numbering and its start. The items after the moved ones stay in their
// list too, unless the move cut them off from it: they go on with the list now
// before them, if it is of their kind, or start one of their own.
void moveItems(const QTextBlock &from, const QTextBlock &to, int by)
{
    if (by > 0 && !hasItemBefore(from))
        return;
    QTextBlock first = from;
    while (sameListRun(first.previous(), from))
        first = first.previous();
    // The moved ones reach to the end of the last one's nested items.
    int under = listDepth(to);
    for (QTextBlock b = from; b != to; b = b.next())
        under = qMin(under, listDepth(b));
    QTextBlock end = to;
    while (sameListRun(end.next(), to) && listDepth(end.next()) > under)
        end = end.next();
    enum Part : std::uint8_t {
        Before,
        Moved,
        GoesAlong, // (nested under a moved one)
        After,
    };
    struct Item
    {
        QTextBlock block;
        QTextList *own; // the list it was in
        int depth;      // the one it gets (0 or less: a paragraph)
        Part part;
    };
    QList<Item> items;
    QList<QTextList *> cut; // the lists that a moved item leaves
    int above = 0;          // the depth of the item before
    int movedAt = 0;        // the level of the moved item we are under, 0: none
    for (QTextBlock b = first; b == first || sameListRun(b, first); b = b.next()) {
        const int was = listDepth(b);
        Part part = b.position() < from.position() ? Before : b.position() > end.position() ? After : GoesAlong;
        if (part == GoesAlong && (!movedAt || was <= movedAt)) {
            part = Moved;
            movedAt = was;
            cut.append(b.textList());
        }
        // No item ends up more than one level under the one before it.
        const int depth = part == Before ? was : qMin(was + (part == After ? 0 : by), above + 1);
        items.append({b, b.textList(), depth, part});
        above = qMax(0, depth);
    }
    // Whether all of a list's items end up at one depth: none is left behind.
    const auto whole = [&items](const QTextList *l, int depth) {
        qsizetype there = 0;
        for (const Item &it : items)
            there += it.own == l && it.depth == depth;
        return there == l->count();
    };
    struct Open
    {
        QTextList *list; // what the item is in now
        QTextList *was;  // and the one it was in
        int depth;
    };
    QList<Open> open;
    QList<QTextList *> used; // the lists that have an item in place already
    for (const Item &it : std::as_const(items)) {
        const QTextBlock &blk = it.block;
        if (it.depth <= 0) {
            blk.textList()->remove(blk);
            QTextBlockFormat bf = blk.blockFormat();
            bf.setIndent(0);
            QTextCursor(blk).setBlockFormat(bf);
            open.clear();
            continue;
        }
        while (!open.isEmpty() && open.last().depth > it.depth)
            open.removeLast();
        QTextList *own = it.own;
        const bool numbered = numberedList(own);
        const bool elsewhere = listDepth(blk) != it.depth;
        if (!open.isEmpty() && open.last().depth == it.depth) {
            const Open &o = open.last();
            const bool joins = o.list == own || it.part == Moved || (it.part == GoesAlong && o.was == own)
                    || (it.part == After && numberedList(o.list) == numbered
                        && (elsewhere || used.contains(own) || cut.contains(own)));
            if (joins) {
                if (o.list != own)
                    o.list->add(blk);
                continue;
            }
            open.removeLast();
        }
        QTextList *list = own;
        if (it.part != Before && (elsewhere || used.contains(own))) {
            QTextListFormat lf;
            if (!used.contains(own) && whole(own, it.depth))
                lf = own->format();
            lf.setIndent(it.depth);
            lf.setStyle(numbered                ? QTextListFormat::ListDecimal
                                : it.depth == 1 ? QTextListFormat::ListDisc
                                : it.depth == 2 ? QTextListFormat::ListCircle
                                                : QTextListFormat::ListSquare);
            list = QTextCursor(blk).createList(lf);
        }
        used.append(list);
        open.append({list, own, it.depth});
    }
}

// Apply one of the formatting bar's commands to a..b. a and b are QML's
// selection, which can be stale (the text changed under it): both are
// clamped into the document first, so no command lands at the start
// instead (QTextCursor ignores a position out of range).
void applyOp(QTextDocument *doc, int a, int b, const QString &op, const QString &arg)
{
    const int last = doc->characterCount() - 1;
    a = qBound(0, a, last);
    b = qBound(0, b, last);
    if (op == u"imported") {
        // (Before the edit block and the block formats the commands set.)
        fixImported(doc, a, b);
        return;
    }
    QTextCursor c = selection(doc, a, b);
    QTextCursor blocks(doc);
    blocks.setPosition(qMin(a, b));
    blocks.setPosition(qMax(a, b), QTextCursor::KeepAnchor);
    const QTextCharFormat here = c.charFormat();
    c.beginEditBlock();
    QTextCharFormat f;
    if (op == u"bold") {
        f.setFontWeight(here.fontWeight() >= QFont::DemiBold ? QFont::Normal : QFont::Bold);
        c.mergeCharFormat(f);
    } else if (op == u"italic") {
        f.setFontItalic(!here.fontItalic());
        c.mergeCharFormat(f);
    } else if (op == u"underline") {
        f.setFontUnderline(!here.fontUnderline());
        c.mergeCharFormat(f);
    } else if (op == u"strike") {
        f.setFontStrikeOut(!here.fontStrikeOut());
        c.mergeCharFormat(f);
    } else if (op == u"bg" || op == u"fg") {
        // Each run keeps its other formats.
        const int prop = op == u"bg" ? QTextFormat::BackgroundBrush : QTextFormat::ForegroundBrush;
        if (arg.isEmpty()) {
            eachRun(doc, c.selectionStart(), c.selectionEnd(), [prop](QTextCharFormat &cf) {
                cf.clearProperty(prop);
                return true;
            });
        } else {
            f.setProperty(prop, QBrush(QColor(arg)));
            c.mergeCharFormat(f);
        }
    } else if (op == u"size") {
        eachRun(doc, c.selectionStart(), c.selectionEnd(), [&arg](QTextCharFormat &cf) {
            if (arg.isEmpty())
                cf.clearProperty(QTextFormat::FontPixelSize);
            else
                cf.setProperty(QTextFormat::FontPixelSize, arg.toInt());
            return true;
        });
    } else if (op == u"code") {
        const bool on = !here.boolProperty(InlineCode);
        eachRun(doc, c.selectionStart(), c.selectionEnd(), [on](QTextCharFormat &cf) {
            if (on) {
                cf.setProperty(InlineCode, true);
                cf.setFontFamilies({QString::fromLatin1(Mono)});
                cf.setBackground(Qt::white);
            } else {
                cf.clearProperty(InlineCode);
                cf.clearProperty(QTextFormat::FontFamilies);
                cf.clearProperty(QTextFormat::BackgroundBrush);
            }
            return true;
        });
    } else if (op == u"clear") {
        // Clear all formatting: keep links and mentions.
        eachRun(doc, c.selectionStart(), c.selectionEnd(), [](QTextCharFormat &cf) {
            if (cf.isImageFormat())
                return false;
            QTextCharFormat plain;
            if (cf.isAnchor()) {
                plain.setAnchor(true);
                plain.setAnchorHref(cf.anchorHref());
                plain.setForeground(cf.foreground());
            }
            cf = plain;
            return true;
        });
        QTextBlockFormat bf;
        bf.setHeadingLevel(0);
        blocks.mergeBlockFormat(bf);
    } else if (op == u"heading") {
        const int level = arg.toInt();
        QTextBlockFormat bf;
        bf.setHeadingLevel(level);
        blocks.mergeBlockFormat(bf);
        // Teams' rich style sizes: Heading 1 18 light, 2 14 bold, 3 12 bold.
        QTextCursor whole(doc);
        whole.setPosition(blocks.selectionStart());
        whole.movePosition(QTextCursor::StartOfBlock);
        whole.setPosition(blocks.selectionEnd(), QTextCursor::KeepAnchor);
        whole.movePosition(QTextCursor::EndOfBlock, QTextCursor::KeepAnchor);
        headingChars(doc, whole, level);
    } else if (op == u"indent" || op == u"outdent") {
        const int d = op == u"indent" ? 1 : -1;
        QTextBlock blk = doc->findBlock(blocks.selectionStart());
        const QTextBlock last = doc->findBlock(blocks.selectionEnd());
        while (blk.isValid()) {
            QTextBlock to = blk;
            if (blk.textList()) {
                while (to != last && sameListRun(to.next(), blk))
                    to = to.next();
                moveItems(blk, to, d);
            } else {
                QTextBlockFormat bf = blk.blockFormat();
                bf.setIndent(qMax(0, bf.indent() + d));
                QTextCursor(blk).setBlockFormat(bf);
            }
            if (to == last)
                break;
            blk = to.next();
        }
    } else if (op == u"table") {
        // Insert table's grid: "{columns}x{rows}".
        const QStringList cr = arg.split(QLatin1Char('x'));
        const int cols = cr.value(0).toInt(), rows = cr.value(1).toInt();
        if (cols >= 1 && rows >= 1 && cols <= 7 && rows <= 5) {
            QTextCursor at(doc);
            at.setPosition(qMax(a, b));
            if (!at.currentTable()) {
                QTextTableFormat tf;
                QTextTable *t = at.insertTable(rows, cols, tf);
                styleTable(t);
            }
        }
    } else if (op.startsWith(u"table-")) {
        // Insert column or row ▸ / Delete column, row, or table ▸.
        QTextCursor at(doc);
        at.setPosition(qMax(a, b));
        if (QTextTable *t = at.currentTable()) {
            const QTextTableCell cell = t->cellAt(at);
            const int r = cell.row(), col = cell.column();
            if (op == u"table-col-right")
                t->insertColumns(col + 1, 1);
            else if (op == u"table-col-left")
                t->insertColumns(col, 1);
            else if (op == u"table-row-above")
                t->insertRows(r, 1);
            else if (op == u"table-row-below")
                t->insertRows(r + 1, 1);
            else if (op == u"table-del-col")
                t->removeColumns(col, 1); // the last one takes the table
            else if (op == u"table-del-row")
                t->removeRows(r, 1);
            else if (op == u"table-del")
                t->removeRows(0, t->rows());
            if (op.contains(u"col-") || op.contains(u"row-"))
                styleTable(t);
        }
    } else if (op == u"hr") {
        QTextCursor at(doc);
        at.setPosition(qMax(a, b));
        at.movePosition(QTextCursor::EndOfBlock);
        QTextBlockFormat rule;
        rule.setProperty(RuleBlock, true);
        rule.setProperty(QTextFormat::BlockTrailingHorizontalRulerWidth,
                         QTextLength(QTextLength::PercentageLength, 100));
        at.insertBlock(rule);
        at.insertBlock(QTextBlockFormat());
    } else if (op == u"quote") {
        const bool on = !doc->findBlock(blocks.selectionStart()).blockFormat().boolProperty(QuoteBlock);
        QTextBlock blk = doc->findBlock(blocks.selectionStart());
        const QTextBlock last = doc->findBlock(blocks.selectionEnd());
        while (blk.isValid()) {
            QTextBlockFormat bf = blk.blockFormat();
            if (on)
                bf.setProperty(QuoteBlock, true);
            else
                bf.clearProperty(QuoteBlock);
            QTextCursor(blk).setBlockFormat(bf);
            if (blk == last)
                break;
            blk = blk.next();
        }
        // A quote that ends the box gets an empty paragraph after it, as
        // Teams' Quote (button, Ctrl+Alt+4 or ">") makes one, so there is
        // somewhere to type after the quote (it is sent too:
        // "<blockquote>…</blockquote><p>&nbsp;</p>", Teams web 2026-12-09).
        if (on && !last.next().isValid()) {
            QTextCursor after(doc);
            after.setPosition(last.position() + last.length() - 1);
            // (A plain paragraph: no heading, list, indent or code of the
            // quoted block carries into it.)
            after.insertBlock(QTextBlockFormat(), QTextCharFormat());
            if (QTextList *l = after.block().textList())
                l->remove(after.block());
            after.setBlockFormat(QTextBlockFormat());
        }
    } else if (op == u"codeblock") {
        // A code line under the current paragraph (or this one, if empty).
        QTextCursor at(doc);
        at.setPosition(qMax(a, b));
        QTextBlockFormat bf;
        bf.setProperty(CodeBlockP, true);
        bf.setProperty(BlockLang, QStringLiteral("plaintext"));
        bf.setProperty(CodeAuto, true);
        QTextCharFormat mono;
        mono.setFontFamilies({QString::fromLatin1(Mono)});
        mono.setProperty(QTextFormat::FontPixelSize, 14);
        if (at.block().text().isEmpty()) {
            at.setBlockFormat(bf);
            at.setBlockCharFormat(mono);
            at.setCharFormat(mono);
        } else {
            at.movePosition(QTextCursor::EndOfBlock);
            at.insertBlock(bf, mono);
        }
    } else if (op == u"ul" || op == u"ol") {
        const auto style = op == u"ol" ? QTextListFormat::ListDecimal : QTextListFormat::ListDisc;
        QTextList *list = doc->findBlock(blocks.selectionStart()).textList();
        if (list && list->format().style() == style) {
            // Out of the list.
            QTextBlock blk = doc->findBlock(blocks.selectionStart());
            const QTextBlock last = doc->findBlock(blocks.selectionEnd());
            while (blk.isValid()) {
                if (QTextList *l = blk.textList())
                    l->remove(blk);
                QTextBlockFormat bf = blk.blockFormat();
                bf.setIndent(0);
                QTextCursor(blk).setBlockFormat(bf);
                if (blk == last)
                    break;
                blk = blk.next();
            }
        } else if (list) {
            QTextListFormat lf = list->format();
            lf.setStyle(style);
            list->setFormat(lf);
        } else {
            QTextListFormat lf;
            lf.setStyle(style);
            blocks.createList(lf);
        }
    } else if (op == u"link") {
        // arg: the address, a tab, the text to show.
        const QString href = arg.section(QLatin1Char('\t'), 0, 0);
        QString text = arg.section(QLatin1Char('\t'), 1);
        QTextCursor at(doc);
        at.setPosition(qMin(a, b));
        at.setPosition(qMax(a, b), QTextCursor::KeepAnchor);
        if (text.isEmpty())
            text = at.hasSelection() ? at.selectedText() : href;
        QTextCharFormat lf = at.charFormat();
        lf.setAnchor(true);
        lf.setAnchorHref(href);
        lf.setForeground(linkColor());
        at.insertText(text, lf);
        QTextCharFormat plain = lf;
        plain.setAnchor(false);
        plain.setAnchorHref(QString());
        plain.clearForeground();
        at.setCharFormat(plain);
    } else if (op == u"unlink") {
        // Text typed after a link stays outside it (Teams' AutoLink).
        QTextCursor at(doc);
        at.setPosition(qMin(a, b));
        at.setPosition(qMax(a, b), QTextCursor::KeepAnchor);
        QTextCharFormat f;
        f.setAnchor(false);
        f.setAnchorHref(QString());
        f.clearForeground();
        at.mergeCharFormat(f);
        QTextCharFormat plain = at.charFormat();
        plain.setAnchor(false);
        plain.setAnchorHref(QString());
        plain.clearForeground();
        at.setCharFormat(plain);
    } else if (op == u"newblock") {
        // A new plain paragraph at the end (as Enter after the last line).
        QTextCursor at(doc);
        at.movePosition(QTextCursor::End);
        at.insertBlock(QTextBlockFormat(), QTextCharFormat());
    } else if (op == u"reset") {
        // An emptied box starts again as a plain paragraph (CKEditor resets
        // its whole content when everything goes, so a sent heading, quote,
        // list or code block doesn't carry into the next message).
        if (doc->characterCount() <= 1) {
            QTextCursor all(doc);
            if (QTextList *l = all.currentList())
                l->remove(all.block());
            all.setBlockFormat(QTextBlockFormat());
            all.setBlockCharFormat(QTextCharFormat());
            all.setCharFormat(QTextCharFormat());
        }
    } else if (op == u"uncode") {
        // The blocks lose their code block marks (a code block moved into a
        // Loop component: Make this collaborative).
        QTextBlock blk = doc->findBlock(blocks.selectionStart());
        const QTextBlock last = doc->findBlock(blocks.selectionEnd());
        while (blk.isValid()) {
            QTextBlockFormat bf = blk.blockFormat();
            bf.clearProperty(CodeBlockP);
            bf.clearProperty(BlockLang);
            bf.clearProperty(CodeAuto);
            bf.setLeftMargin(0);
            bf.setRightMargin(0);
            bf.setTopMargin(0);
            bf.setBottomMargin(0);
            bf.setLineHeight(100, QTextBlockFormat::ProportionalHeight);
            QTextCursor bc(blk);
            bc.setBlockFormat(bf);
            bc.setBlockCharFormat(QTextCharFormat());
            if (blk == last)
                break;
            blk = blk.next();
        }
    } else if (op == u"lang" || op == u"autolang") {
        // The whole code block takes the language (picking one ends
        // auto-detection), or turns Auto-detect language on or off.
        QTextBlock blk = doc->findBlock(blocks.selectionStart());
        while (blk.previous().isValid() && blk.previous().blockFormat().boolProperty(CodeBlockP))
            blk = blk.previous();
        for (; blk.isValid() && blk.blockFormat().boolProperty(CodeBlockP); blk = blk.next()) {
            QTextBlockFormat bf = blk.blockFormat();
            if (op == u"lang") {
                bf.setProperty(BlockLang, codeLanguage(arg));
                bf.setProperty(CodeAuto, false);
            } else {
                bf.setProperty(CodeAuto, arg == u"1");
            }
            QTextCursor(blk).setBlockFormat(bf);
        }
    }
    normalize(doc);
    c.endEditBlock();
}

// Spaces as Teams' word rule sees them: white space, and a picture (an
// emoticon) between words.
bool wordGap(QChar ch)
{
    return ch.isSpace() || ch == QChar::ObjectReplacementCharacter || ch == QChar::LineSeparator;
}

// The word Ctrl+B/I/U (or the bar's button, or Ctrl+K's text) takes when
// nothing is selected, as Teams' editor picks it (Teams web 2026-12-09):
// the white-space-delimited run around the cursor ("alpha," with its
// comma), when the cursor is inside its paragraph's text (not at its
// start or end) and touches it; else none (-1, -1): the format is then
// for the next text typed.
std::pair<int, int> caretWord(QTextDocument *doc, int pos)
{
    const int last = doc->characterCount() - 1;
    if (pos <= 0 || pos > last)
        return {-1, -1};
    const QTextBlock blk = doc->findBlock(pos);
    const QString text = blk.text();
    const int off = pos - blk.position();
    if (off <= 0 || off >= text.size())
        return {-1, -1};
    if (wordGap(text.at(off - 1)) && wordGap(text.at(off)))
        return {-1, -1};
    int a = off, b = off;
    while (a > 0 && !wordGap(text.at(a - 1)))
        --a;
    while (b < text.size() && !wordGap(text.at(b)))
        ++b;
    return {blk.position() + a, blk.position() + b};
}

// Teams' Markdown autoformat (its compose editor, measured on Teams web
// 2026-12-09), run after a character is typed just before `pos`. It
// returns {pos, off} (the cursor's new place and the inline format the
// next typed text leaves off) or {} when nothing matched. The change is
// one edit block, so one Ctrl+Z gives back the typed marks, as Teams'
// does.
// - At a paragraph's start: "# " Heading 1, "## " Heading 2, "### " (or
//   more #) Heading 3, ">" a quote (no space needed), "1. " a numbered
//   list, "- " or "* " a bulleted list, "```" a code block.
// - Inline, when the closing mark is typed: *bold*, _italic_, ~strike~
//   and `code` (the opening mark at the start or after a space, the text
//   inside not starting or ending with a space; ** __ ~~ `` stay as typed).
// - [text](https://…) a link (text of two characters or more).
QJsonObject autoformat(QTextDocument *doc, int pos)
{
    QJsonObject none;
    const int last = doc->characterCount() - 1;
    if (pos <= 0 || pos > last)
        return none;
    const QTextBlock blk = doc->findBlock(pos);
    const int start = blk.position();
    if (pos <= start)
        return none;
    const QTextBlockFormat bf = blk.blockFormat();
    if (bf.boolProperty(CodeBlockP) || bf.boolProperty(RuleBlock))
        return none;
    QTextCursor probe(doc);
    probe.setPosition(pos);
    // Typing inside inline code formats nothing.
    if (probe.charFormat().boolProperty(InlineCode))
        return none;
    const QString before = blk.text().left(pos - start);
    const QChar typed = before.back();
    QTextCursor edit(doc);
    auto done = [](int at, const QString &off) {
        QJsonObject o;
        o.insert(QStringLiteral("pos"), at);
        o.insert(QStringLiteral("off"), off);
        return o;
    };

    // At a plain paragraph's start (not in a list, quote, heading or table).
    const bool plainBlock = !blk.textList() && !bf.boolProperty(QuoteBlock) && bf.headingLevel() == 0
            && !QTextCursor(blk).currentTable();
    if (plainBlock) {
        QString op, arg;
        static const QRegularExpression heading(QStringLiteral("^(#+) $"));
        if (const auto m = heading.match(before); m.hasMatch()) {
            op = QStringLiteral("heading");
            arg = QString::number(qMin(3, int(m.capturedLength(1))));
        } else if (before == u">") {
            op = QStringLiteral("quote");
        } else if (before == u"1. ") {
            op = QStringLiteral("ol");
        } else if (before == u"- " || before == u"* ") {
            op = QStringLiteral("ul");
        } else if (before == u"```") {
            op = QStringLiteral("codeblock");
        }
        if (!op.isEmpty()) {
            edit.beginEditBlock();
            QTextCursor del(doc);
            del.setPosition(start);
            del.setPosition(pos, QTextCursor::KeepAnchor);
            del.removeSelectedText();
            applyOp(doc, start, start, op, arg);
            edit.endEditBlock();
            // (``` before text: the code block comes after that text, and
            // the cursor goes into it.)
            const QTextBlock made = doc->findBlock(start);
            if (op == u"codeblock" && !made.blockFormat().boolProperty(CodeBlockP) && made.next().isValid())
                return done(made.next().position(), QString());
            return done(start, QString());
        }
    }

    // Inline marks.
    static const struct
    {
        char16_t mark;
        const char *op;
    } marks[] = {{u'*', "bold"}, {u'_', "italic"}, {u'~', "strike"}, {u'`', "code"}};
    for (const auto &mk : marks) {
        if (typed != QChar(mk.mark))
            continue;
        const QString d = QRegularExpression::escape(QString(QChar(mk.mark)));
        const QRegularExpression re(QStringLiteral("(^|\\s)%1([^\\s%1](?:[^%1]*[^\\s%1])?)%1$").arg(d),
                                    QRegularExpression::UseUnicodePropertiesOption);
        const auto m = re.match(before);
        if (!m.hasMatch())
            return none;
        const int open = start + int(m.capturedEnd(1));
        const int innerLen = int(m.capturedLength(2));
        edit.beginEditBlock();
        QTextCursor del(doc);
        del.setPosition(pos - 1);
        del.setPosition(pos, QTextCursor::KeepAnchor);
        del.removeSelectedText();
        del.setPosition(open);
        del.setPosition(open + 1, QTextCursor::KeepAnchor);
        del.removeSelectedText();
        const QString op = QString::fromLatin1(mk.op);
        if (op == u"code") {
            eachRun(doc, open, open + innerLen, [](QTextCharFormat &cf) {
                cf.setProperty(InlineCode, true);
                cf.setFontFamilies({QString::fromLatin1(Mono)});
                cf.setBackground(Qt::white);
                return true;
            });
        } else {
            QTextCursor run(doc);
            run.setPosition(open);
            run.setPosition(open + innerLen, QTextCursor::KeepAnchor);
            QTextCharFormat f;
            if (op == u"bold")
                f.setFontWeight(QFont::Bold);
            else if (op == u"italic")
                f.setFontItalic(true);
            else
                f.setFontStrikeOut(true);
            run.mergeCharFormat(f);
        }
        edit.endEditBlock();
        return done(pos - 2, op);
    }

    // [text](address)
    if (typed == u')') {
        static const QRegularExpression link(QStringLiteral("\\[([^\\]]{2,})\\]\\((https?://[^\\s)]+)\\)$"),
                                             QRegularExpression::CaseInsensitiveOption);
        const auto m = link.match(before);
        if (!m.hasMatch())
            return none;
        const int from = start + int(m.capturedStart(0));
        const QString text = m.captured(1);
        edit.beginEditBlock();
        applyOp(doc, from, pos, QStringLiteral("link"), m.captured(2) + QLatin1Char('\t') + text);
        edit.endEditBlock();
        return done(from + int(text.size()), QStringLiteral("link"));
    }
    return none;
}

} // namespace

// The word a format takes with nothing selected ("a,b"), or "" (the
// format is for the next text typed instead).
extern "C" char *ost_rich_caret_word(void *helper, int pos) noexcept
{
    QTextDocument *doc = documentOf(helper);
    if (!doc)
        return dup(QString());
    const auto [a, b] = caretWord(doc, pos);
    return dup(a < 0 ? QString() : QStringLiteral("%1,%2").arg(a).arg(b));
}

// Teams' Markdown autoformat after a typed character (see autoformat), as
// JSON {pos, off} or {}.
extern "C" char *ost_rich_autoformat(void *helper, int pos) noexcept
{
    QTextDocument *doc = documentOf(helper);
    if (!doc)
        return dup(QStringLiteral("{}"));
    return dup(QString::fromUtf8(QJsonDocument(autoformat(doc, pos)).toJson(QJsonDocument::Compact)));
}

extern "C" void ost_rich_apply(void *helper, int a, int b, const char *op_utf8, const char *arg_utf8) noexcept
{
    if (QTextDocument *doc = documentOf(helper))
        applyOp(doc, a, b, QString::fromUtf8(op_utf8), QString::fromUtf8(arg_utf8));
}

// What applies at `pos` (for the bar's pressed buttons and Rich style):
// JSON {bold, italic, underline, strike, code, heading, quote, codeBlock,
// lang, list ("ul"/"ol"/"")}.
extern "C" char *ost_rich_state(void *helper, int pos) noexcept
{
    QTextDocument *doc = documentOf(helper);
    if (!doc)
        return dup(QStringLiteral("{}"));
    QTextCursor c(doc);
    c.setPosition(qBound(0, pos, doc->characterCount() - 1));
    const QTextCharFormat f = c.charFormat();
    const QTextBlock blk = c.block();
    const bool code = blk.blockFormat().boolProperty(CodeBlockP);
    QString list;
    if (QTextList *l = blk.textList())
        list = l->format().style() == QTextListFormat::ListDecimal ? QStringLiteral("ol") : QStringLiteral("ul");
    const bool headingWeight = f.boolProperty(HeadingWeight);
    // In a table: the next and previous cells' starts (-1 past either end),
    // for Tab and Shift+Tab.
    bool table = false;
    int next = -1, prev = -1;
    if (QTextTable *t = c.currentTable()) {
        const QTextTableCell cell = t->cellAt(c);
        const int i = cell.row() * t->columns() + cell.column();
        const int n = t->rows() * t->columns();
        table = true;
        if (i + 1 < n)
            next = t->cellAt((i + 1) / t->columns(), (i + 1) % t->columns()).lastCursorPosition().position();
        if (i > 0)
            prev = t->cellAt((i - 1) / t->columns(), (i - 1) % t->columns()).lastCursorPosition().position();
    }
    // Built as JSON (never pasted into a string): the language comes from
    // the document, which an imported message fills.
    QJsonObject o;
    o.insert(QStringLiteral("link"), f.isAnchor());
    o.insert(QStringLiteral("table"), table);
    o.insert(QStringLiteral("nextCell"), next);
    o.insert(QStringLiteral("prevCell"), prev);
    o.insert(QStringLiteral("empty"), blk.length() <= 1);
    o.insert(QStringLiteral("bold"), !headingWeight && f.fontWeight() >= QFont::DemiBold);
    o.insert(QStringLiteral("italic"), f.fontItalic());
    o.insert(QStringLiteral("underline"), f.fontUnderline() && !f.isAnchor());
    o.insert(QStringLiteral("strike"), f.fontStrikeOut());
    o.insert(QStringLiteral("code"), f.boolProperty(InlineCode));
    o.insert(QStringLiteral("heading"), blk.blockFormat().headingLevel());
    o.insert(QStringLiteral("quote"), blk.blockFormat().boolProperty(QuoteBlock));
    o.insert(QStringLiteral("codeBlock"), code);
    const QString lang = code ? blk.blockFormat().stringProperty(BlockLang) : QString();
    o.insert(QStringLiteral("lang"), lang.isEmpty() ? lang : codeLanguage(lang));
    o.insert(QStringLiteral("list"), list);
    // How deep the item is (0 outside a list) and whether it can be nested
    // under the one before it, for Tab and Shift+Tab (TASK-1173).
    o.insert(QStringLiteral("listDepth"), listDepth(blk));
    o.insert(QStringLiteral("listPrev"), hasItemBefore(blk));
    return dup(QString::fromUtf8(QJsonDocument(o).toJson(QJsonDocument::Compact)));
}

// The document as clean HTML: p/h1-3/hr/blockquote/pre/ul/ol, b/i/u/s,
// spans with background-color, color and font-size (px), code, links and
// images. Free it with ost_rich_free.
extern "C" char *ost_rich_export(void *helper) noexcept
{
    QTextDocument *doc = documentOf(helper);
    if (!doc)
        return dup(QString());
    return dup(documentHtml(doc));
}

namespace {

// ost_rich_regions' JSON; a code block that auto-detects its language
// takes the one found.
QString regionsJson(QTextDocument *doc)
{
    QJsonArray parts;
    for (QTextBlock b = doc->begin(); b.isValid();) {
        const QTextBlockFormat f = b.blockFormat();
        const bool q = f.boolProperty(QuoteBlock), code = f.boolProperty(CodeBlockP);
        if (!q && !code) {
            b = b.next();
            continue;
        }
        const int mark = q ? QuoteBlock : CodeBlockP;
        const int start = b.position();
        int end = start, lines = 0;
        QString lang = f.stringProperty(BlockLang);
        const bool autoLang = code && f.boolProperty(CodeAuto);
        const QTextBlock first = b;
        QStringList text;
        for (; b.isValid() && b.blockFormat().boolProperty(mark); b = b.next()) {
            end = b.position() + qMax(0, b.length() - 1);
            text << b.text();
            ++lines;
        }
        if (autoLang) {
            const QString found = detectLanguage(text.join(QLatin1Char('\n')));
            if (!found.isEmpty() && found != lang) {
                lang = found;
                // Part of the edit that changed the code (this runs once the
                // text changed): one step with it in the undo stack, not one
                // step of its own per line.
                QTextCursor edit(doc);
                edit.joinPreviousEditBlock();
                for (QTextBlock l = first; l.isValid() && l.blockFormat().boolProperty(CodeBlockP); l = l.next()) {
                    QTextBlockFormat lf = l.blockFormat();
                    lf.setProperty(BlockLang, found);
                    edit.setPosition(l.position());
                    edit.setBlockFormat(lf);
                }
                edit.endEditBlock();
            }
        }
        QJsonObject o;
        o.insert(QStringLiteral("kind"), q ? QStringLiteral("quote") : QStringLiteral("code"));
        o.insert(QStringLiteral("start"), start);
        o.insert(QStringLiteral("end"), end);
        o.insert(QStringLiteral("lang"), code && !lang.isEmpty() ? codeLanguage(lang) : lang);
        o.insert(QStringLiteral("lines"), lines);
        o.insert(QStringLiteral("auto"), autoLang);
        parts.append(o);
    }
    return QString::fromUtf8(QJsonDocument(parts).toJson(QJsonDocument::Compact));
}

} // namespace

// The quote and code runs, for QML to draw Teams' box and card behind
// them: JSON [{kind: "quote"|"code", start, end, lang, lines}].
extern "C" char *ost_rich_regions(void *helper) noexcept
{
    QTextDocument *doc = documentOf(helper);
    return dup(doc ? regionsJson(doc) : QStringLiteral("[]"));
}

// Received messages' inline code. Teams draws `code` as an inline box
// (padding 4, a hairline border, margin 0 2); Qt's rich text can't, so QML
// draws the box behind the text, and here the text gets the room the box's
// sides take, and the box's place is found in the laid-out lines.
namespace {

// The TextEdit the helper sits in (directly, or inside a Loader).
QQuickItem *receivedEdit(void *helper)
{
    for (QQuickItem *i = static_cast<QQuickItem *>(helper); i; i = i->parentItem())
        if (i->property("textDocument").value<QQuickTextDocument *>())
            return i;
    return nullptr;
}

struct CodeRun
{
    int start, end; // document positions, end exclusive
    QFont font;
};

bool sameRoom(const QTextFormat &f, qreal room)
{
    return f.hasProperty(CodeRoom) && qAbs(f.doubleProperty(CodeRoom) - room) < 0.001;
}

} // namespace

// The device pixel ratio the helper is drawn at.
extern "C" double ost_rich_dpr(void *helper) noexcept
{
    auto *item = static_cast<QQuickItem *>(helper);
    if (item && item->window())
        return item->window()->effectiveDevicePixelRatio();
    return qApp ? qApp->devicePixelRatio() : 1.0;
}

// The runs set in `family` (the stylesheet's `code` font) get `room` px
// beside them: after the character before each run (or as the first line's
// indent when the run starts its paragraph) and after the run's last
// character, as letter spacing, so no text is added. Then each run's piece
// on each line, as JSON {settled, runs: [{x0, x1, base, ascent, descent,
// open_start, open_end}]} in the TextEdit's coordinates: x0/x1 where the run's glyphs
// start and where the room after it ends, the line's baseline, the code
// font's ascent and descent, and whether the run carries on from the line
// before or onto the next (a wrapped run). Free it with ost_rich_free.
extern "C" char *ost_rich_code_runs(void *helper, const char *family_utf8, double room) noexcept
{
    QQuickItem *edit = receivedEdit(helper);
    auto *qdoc = edit ? edit->property("textDocument").value<QQuickTextDocument *>() : nullptr;
    QTextDocument *doc = qdoc ? qdoc->textDocument() : nullptr;
    if (!doc)
        return dup(QStringLiteral("{\"settled\":true,\"runs\":[]}"));
    const QString family = QString::fromUtf8(family_utf8);
    QList<QPair<QTextBlock, QList<CodeRun>>> blocks;
    for (QTextBlock b = doc->begin(); b.isValid(); b = b.next()) {
        QList<CodeRun> runs;
        for (auto it = b.begin(); !it.atEnd(); ++it) {
            const QTextFragment fr = it.fragment();
            if (!fr.isValid() || !fr.charFormat().property(QTextFormat::FontFamilies).toStringList().contains(family))
                continue;
            const int s = fr.position(), e = s + fr.length();
            if (!runs.isEmpty() && runs.last().end == s)
                runs.last().end = e;
            else
                runs.append({s, e, fr.charFormat().font().resolve(doc->defaultFont())});
        }
        if (!runs.isEmpty())
            blocks.append({b, runs});
    }
    // The room, once per text (the document is new whenever the text is).
    QTextCursor c(doc);
    QTextCharFormat spaced;
    spaced.setFontLetterSpacingType(QFont::AbsoluteSpacing);
    spaced.setFontLetterSpacing(room);
    spaced.setProperty(CodeRoom, room);
    // Changed now, or not laid out (for this width) yet: the places may
    // move once the TextEdit has laid the text out again, so QML asks again.
    const qreal width
            = edit->width() - edit->property("leftPadding").toReal() - edit->property("rightPadding").toReal();
    bool settled = qAbs(doc->textWidth() - width) < 0.5;
    const auto spaceAfter = [&](int pos) {
        c.setPosition(pos);
        c.setPosition(pos + 1, QTextCursor::KeepAnchor);
        if (!sameRoom(c.charFormat(), room)) {
            c.mergeCharFormat(spaced);
            settled = false;
        }
    };
    for (const auto &[b, runs] : blocks) {
        for (const CodeRun &r : runs) {
            if (r.start > b.position()) {
                spaceAfter(r.start - 1);
            } else if (!sameRoom(b.blockFormat(), room)) {
                QTextBlockFormat bf = b.blockFormat();
                bf.setTextIndent(room);
                bf.setProperty(CodeRoom, room);
                c.setPosition(b.position());
                c.setBlockFormat(bf);
                settled = false;
            }
            spaceAfter(r.end - 1);
        }
    }
    QAbstractTextDocumentLayout *layout = doc->documentLayout();
    QStringList parts;
    for (const auto &[b, runs] : blocks) {
        // (Laying the block out if it isn't yet.)
        const QRectF bounds = layout->blockBoundingRect(b);
        const QPointF origin = bounds.topLeft();
        const QTextLayout *tl = b.layout();
        if (bounds.isNull() || !tl || tl->lineCount() == 0) {
            settled = false;
            continue;
        }
        const int at = b.position();
        const QString text = b.text();
        for (const CodeRun &r : runs) {
            const QFontMetricsF fm(r.font);
            for (int i = 0; i < tl->lineCount(); ++i) {
                const QTextLine line = tl->lineAt(i);
                const int ls = at + line.textStart(), le = ls + line.textLength();
                int s = qMax(r.start, ls), e = qMin(r.end, le);
                if (s >= e)
                    continue;
                const bool openStart = s > r.start, openEnd = e < r.end;
                // A wrapped run's box ends at its last glyph on the line
                // (the spaces it breaks at hang), as a browser draws it.
                while (openEnd && e > s && text.at(e - 1 - at).isSpace())
                    --e;
                while (openStart && s < e && text.at(s - at).isSpace())
                    ++s;
                if (s >= e)
                    continue;
                const qreal base = origin.y() + line.y() + line.ascent()
                        + (line.leadingIncluded() ? qMax<qreal>(0, line.leading()) : 0);
                parts << QStringLiteral("{\"x0\":%1,\"x1\":%2,\"base\":%3,\"ascent\":%4,\"descent\":%5,\"open_start\":%"
                                        "6,\"open_end\":%7}")
                                 .arg(origin.x() + line.cursorToX(s - at), 0, 'f', 3)
                                 .arg(origin.x() + line.cursorToX(e - at), 0, 'f', 3)
                                 .arg(base, 0, 'f', 3)
                                 .arg(fm.ascent(), 0, 'f', 3)
                                 .arg(fm.descent(), 0, 'f', 3)
                                 .arg(QLatin1String(openStart ? "true" : "false"))
                                 .arg(QLatin1String(openEnd ? "true" : "false"));
            }
        }
    }
    return dup(QStringLiteral("{\"settled\":%1,\"runs\":[").arg(QLatin1String(settled ? "true" : "false"))
               + parts.join(QLatin1Char(',')) + QStringLiteral("]}"));
}

// Each position's baseline below the top of its line (QTextLine's ascent,
// with the leading when the line includes it), as a JSON array, null where
// the text isn't laid out: a line holding a taller inline picture sets its
// text lower than the line's height alone tells. Free it with ost_rich_free.
extern "C" char *ost_rich_line_ascents(void *helper, const char *positions_utf8) noexcept
{
    QQuickItem *edit = receivedEdit(helper);
    auto *qdoc = edit ? edit->property("textDocument").value<QQuickTextDocument *>() : nullptr;
    QTextDocument *doc = qdoc ? qdoc->textDocument() : nullptr;
    const QJsonArray positions = QJsonDocument::fromJson(QByteArray(positions_utf8)).array();
    QJsonArray out;
    for (const auto &v : positions) {
        const int pos = v.toInt(-1);
        const QTextBlock b = doc && pos >= 0 ? doc->findBlock(pos) : QTextBlock();
        // (Laying the block out if it isn't yet.)
        if (doc && b.isValid())
            doc->documentLayout()->blockBoundingRect(b);
        const QTextLayout *tl = b.isValid() ? b.layout() : nullptr;
        const QTextLine line = tl ? tl->lineForTextPosition(pos - b.position()) : QTextLine();
        if (!line.isValid()) {
            out.append(QJsonValue());
            continue;
        }
        out.append(line.ascent() + (line.leadingIncluded() ? qMax<qreal>(0, line.leading()) : 0));
    }
    return dup(QString::fromUtf8(QJsonDocument(out).toJson(QJsonDocument::Compact)));
}

// Build a draft's blocks (compose_blocks JSON) into the empty box, with
// mentions in `mention_color`.
namespace {
void importBlocks(QTextDocument *doc, const char *blocks_utf8, const char *mention_utf8)
{
    if (!doc || !blocks_utf8)
        return;
    const QJsonArray list = QJsonDocument::fromJson(QByteArray(blocks_utf8)).array();
    if (list.isEmpty())
        return;
    Importer in {doc, QColor(QString::fromUtf8(mention_utf8)), {}};
    if (!in.mention.isValid())
        in.mention = linkColor();
    QTextCursor cur(doc);
    cur.movePosition(QTextCursor::End);
    bool fresh = doc->characterCount() <= 1;
    cur.beginEditBlock();
    in.blocks(cur, fresh, list);
    in.codeAuto();
    normalize(doc);
    cur.endEditBlock();
}
} // namespace

extern "C" void ost_rich_import(void *helper, const char *blocks_utf8, const char *mention_utf8) noexcept
{
    importBlocks(documentOf(helper), blocks_utf8, mention_utf8);
}

// For src/rich_text.rs's tests: compose_blocks' JSON built into a document
// of its own (as a draft coming back) and exported as the message's HTML
// (as it is sent). Qt's GUI parts need an application: an offscreen one is
// made for the test process when there is none.
extern "C" char *ost_rich_blocks_to_html(const char *blocks_utf8) noexcept
{
    if (!QGuiApplication::instance()) {
        static int argc = 3;
        static char a0[] = "ost-test", a1[] = "-platform", a2[] = "offscreen";
        static char *argv[] = {a0, a1, a2, nullptr};
        // Kept for the rest of the test process, as an application is.
        static QGuiApplication *app = new QGuiApplication(argc, argv);
        Q_UNUSED(app);
    }
    QTextDocument doc;
    importBlocks(&doc, blocks_utf8, "#6264a7");
    return dup(documentHtml(&doc));
}

namespace {
// A test document: one paragraph per line of `text`; a line starting
// "```" is an auto-detected code block line, a line's "**...**" part bold.
void buildTestDoc(QTextDocument &doc, const char *text_utf8)
{
    QTextCursor c(&doc);
    const QStringList lines = QString::fromUtf8(text_utf8).split(QLatin1Char('\n'));
    for (qsizetype i = 0; i < lines.size(); ++i) {
        QString line = lines[i];
        QTextBlockFormat bf;
        // (A leading backslash keeps the line a plain paragraph: "\\```"
        // is a paragraph holding "```".)
        if (line.startsWith(QLatin1Char('\\'))) {
            line = line.mid(1);
        } else if (line.startsWith(QStringLiteral("```"))) {
            line = line.mid(3);
            bf.setProperty(CodeBlockP, true);
            bf.setProperty(BlockLang, QStringLiteral("plaintext"));
            bf.setProperty(CodeAuto, true);
        }
        if (i == 0)
            c.setBlockFormat(bf);
        else
            c.insertBlock(bf);
        const qsizetype bold = line.indexOf(QStringLiteral("**"));
        const qsizetype boldEnd = bold < 0 ? -1 : line.indexOf(QStringLiteral("**"), bold + 2);
        if (boldEnd < 0) {
            c.insertText(line, QTextCharFormat());
        } else {
            QTextCharFormat strong;
            strong.setFontWeight(QFont::Bold);
            c.insertText(line.left(bold), QTextCharFormat());
            c.insertText(line.mid(bold + 2, boldEnd - bold - 2), strong);
            c.insertText(line.mid(boldEnd + 2), QTextCharFormat());
        }
    }
}

void ensureTestApp()
{
    if (!QGuiApplication::instance()) {
        static int argc = 3;
        static char a0[] = "ost-test", a1[] = "-platform", a2[] = "offscreen";
        static char *argv[] = {a0, a1, a2, nullptr};
        static QGuiApplication *app = new QGuiApplication(argc, argv);
        Q_UNUSED(app);
    }
}
} // namespace

// For src/rich_text.rs's tests: `html` put in as an edit puts a message in
// the box (Qt's HTML import, then "imported", as ComposeBox's setHtml),
// then exported as the message's HTML (TASK-1171). `undone`: one undo and a
// redo first, or "" when that undo doesn't empty the box again (TASK-1180).
extern "C" char *ost_rich_test_edit_html(const char *html_utf8, bool undone) noexcept
{
    ensureTestApp();
    QTextDocument doc;
    QTextCursor(&doc).insertHtml(QString::fromUtf8(html_utf8));
    applyOp(&doc, 0, doc.characterCount(), QStringLiteral("imported"), QString());
    if (undone) {
        doc.undo();
        if (!doc.isEmpty())
            return dup(QString());
        doc.redo();
    }
    return dup(documentHtml(&doc));
}

// For src/rich_text.rs's tests: what was typed in the box (a one-cell table
// holding "x", an empty line after it, then "mine"), with `html` put in front
// of it as ComposeBox's insertHtmlAt(0, html) does (Qt's HTML import, then
// "imported" over what it put in), exported as the message's HTML.
extern "C" char *ost_rich_test_prepend_html(const char *html_utf8) noexcept
{
    ensureTestApp();
    QTextDocument doc;
    QTextCursor c(&doc);
    c.insertTable(1, 1);
    c.insertText(QStringLiteral("x"));
    c.movePosition(QTextCursor::End);
    c.insertBlock();
    c.insertText(QStringLiteral("mine"));
    const int before = doc.characterCount();
    QTextCursor(&doc).insertHtml(QString::fromUtf8(html_utf8));
    applyOp(&doc, 0, doc.characterCount() - before, QStringLiteral("imported"), QString());
    return dup(documentHtml(&doc));
}

// For src/rich_text.rs's tests: `html` put in as an edit puts a message in
// the box (Qt's HTML import, then "imported", as ComposeBox's setHtml), then
// `steps` (';' between them) done as the box does them, and the document
// read: JSON {html (exported as the message's HTML), empty}. A step:
// "start" or "end" (the cursor), "enter" (Enter as ComposeBox's: on an
// empty quote line it leaves the quote, else a new line in the block's
// format), "type:<text>", "quote" (the Quote button at the cursor),
// "undo" or "redo" (TASK-1255); "at:<text>" (the cursor at the end of the
// first paragraph that reads so), "to:<text>" (the selection on from there to
// the end of that one), "indent" or "outdent" there (TASK-1173). Also read:
// depth and prev, the cursor's item as ost_rich_state tells them.
extern "C" char *ost_rich_test_edit_steps(const char *html_utf8, const char *steps_utf8) noexcept
{
    ensureTestApp();
    QTextDocument doc;
    QTextCursor(&doc).insertHtml(QString::fromUtf8(html_utf8));
    applyOp(&doc, 0, doc.characterCount(), QStringLiteral("imported"), QString());
    QTextCursor cur(&doc);
    cur.movePosition(QTextCursor::End);
    const QString steps = QString::fromUtf8(steps_utf8);
    for (const QString &step : steps.split(QLatin1Char(';'), Qt::SkipEmptyParts)) {
        if (step == u"start") {
            cur.movePosition(QTextCursor::Start);
        } else if (step == u"end") {
            cur.movePosition(QTextCursor::End);
        } else if (step == u"enter") {
            if (cur.block().blockFormat().boolProperty(QuoteBlock) && cur.block().length() <= 1)
                applyOp(&doc, cur.position(), cur.position(), QStringLiteral("quote"), QString());
            else
                cur.insertBlock();
        } else if (step.startsWith(u"type:")) {
            cur.insertText(step.mid(5));
        } else if (step == u"quote") {
            applyOp(&doc, cur.position(), cur.position(), QStringLiteral("quote"), QString());
        } else if (step.startsWith(u"at:") || step.startsWith(u"to:")) {
            for (QTextBlock b = doc.begin(); b.isValid(); b = b.next()) {
                if (b.text() != step.mid(3))
                    continue;
                cur.setPosition(b.position() + b.length() - 1,
                                step.startsWith(u"at:") ? QTextCursor::MoveAnchor : QTextCursor::KeepAnchor);
                break;
            }
        } else if (step == u"indent" || step == u"outdent") {
            applyOp(&doc, cur.anchor(), cur.position(), step, QString());
        } else if (step == u"undo") {
            doc.undo();
        } else if (step == u"redo") {
            doc.redo();
        }
    }
    QJsonObject o;
    o.insert(QStringLiteral("html"), documentHtml(&doc));
    o.insert(QStringLiteral("empty"), doc.isEmpty());
    o.insert(QStringLiteral("depth"), listDepth(cur.block()));
    o.insert(QStringLiteral("prev"), hasItemBefore(cur.block()));
    return dup(QString::fromUtf8(QJsonDocument(o).toJson(QJsonDocument::Compact)));
}

// For src/rich_text.rs's tests: a document of `text`'s paragraphs (one per
// line; a line starting "```" is an auto-detected code block line, a
// line's "**...**" part bold), the formatting command `op` applied to
// a..b, and then the regions read (as QML reads them after each change).
// JSON {blocks: [{text, heading, lang}], runs: [{text, size, bold, code}],
// regions, undone: [{lang, bold (its first run)}] after one undo}.
extern "C" char *ost_rich_test_apply(const char *text_utf8, int a, int b, const char *op_utf8,
                                     const char *arg_utf8) noexcept
{
    ensureTestApp();
    QTextDocument doc;
    buildTestDoc(doc, text_utf8);
    doc.clearUndoRedoStacks();
    applyOp(&doc, a, b, QString::fromUtf8(op_utf8), QString::fromUtf8(arg_utf8));
    const QString regions = regionsJson(&doc);
    QJsonArray blocks, runs;
    for (QTextBlock blk = doc.begin(); blk.isValid(); blk = blk.next()) {
        QJsonObject o;
        o.insert(QStringLiteral("text"), blk.text());
        o.insert(QStringLiteral("heading"), blk.blockFormat().headingLevel());
        o.insert(QStringLiteral("lang"), blk.blockFormat().stringProperty(BlockLang));
        blocks.append(o);
        for (auto it = blk.begin(); !it.atEnd(); ++it) {
            const QTextFragment fr = it.fragment();
            if (!fr.isValid())
                continue;
            const QTextCharFormat f = fr.charFormat();
            QJsonObject r;
            r.insert(QStringLiteral("text"), fr.text());
            r.insert(QStringLiteral("size"), f.intProperty(QTextFormat::FontPixelSize));
            r.insert(QStringLiteral("bold"), f.fontWeight() >= QFont::DemiBold);
            r.insert(QStringLiteral("code"), f.boolProperty(InlineCode));
            runs.append(r);
        }
    }
    QJsonObject out;
    out.insert(QStringLiteral("blocks"), blocks);
    out.insert(QStringLiteral("runs"), runs);
    out.insert(QStringLiteral("regions"), QJsonDocument::fromJson(regions.toUtf8()).array());
    // One Ctrl+Z: what it leaves of the command and the read.
    doc.undo();
    QJsonArray undone;
    for (QTextBlock blk = doc.begin(); blk.isValid(); blk = blk.next()) {
        QJsonObject o;
        o.insert(QStringLiteral("lang"), blk.blockFormat().stringProperty(BlockLang));
        o.insert(QStringLiteral("bold"),
                 blk.begin().atEnd() ? false : blk.begin().fragment().charFormat().fontWeight() >= QFont::DemiBold);
        undone.append(o);
    }
    out.insert(QStringLiteral("undone"), undone);
    return dup(QString::fromUtf8(QJsonDocument(out).toJson(QJsonDocument::Compact)));
}

// For src/rich_text.rs's tests: `text` (as buildTestDoc makes it) with
// the cursor at `pos` just after a typed character, Teams' autoformat
// run there. JSON {result, blocks: [{text, heading, quote, list}], runs:
// [{text, bold, italic, strike, code, link}], undone: [texts after one
// undo], word: caretWord(pos) as [a, b]}.
extern "C" char *ost_rich_test_autoformat(const char *text_utf8, int pos) noexcept
{
    ensureTestApp();
    QTextDocument doc;
    buildTestDoc(doc, text_utf8);
    doc.clearUndoRedoStacks();
    const auto [wa, wb] = caretWord(&doc, pos);
    const QJsonObject result = autoformat(&doc, pos);
    QJsonArray blocks, runs, undone;
    for (QTextBlock blk = doc.begin(); blk.isValid(); blk = blk.next()) {
        QJsonObject o;
        o.insert(QStringLiteral("text"), blk.text());
        o.insert(QStringLiteral("heading"), blk.blockFormat().headingLevel());
        o.insert(QStringLiteral("quote"), blk.blockFormat().boolProperty(QuoteBlock));
        o.insert(QStringLiteral("code"), blk.blockFormat().boolProperty(CodeBlockP));
        QString list;
        if (QTextList *l = blk.textList())
            list = l->format().style() == QTextListFormat::ListDecimal ? QStringLiteral("ol") : QStringLiteral("ul");
        o.insert(QStringLiteral("list"), list);
        blocks.append(o);
        for (auto it = blk.begin(); !it.atEnd(); ++it) {
            const QTextFragment fr = it.fragment();
            if (!fr.isValid())
                continue;
            const QTextCharFormat f = fr.charFormat();
            QJsonObject r;
            r.insert(QStringLiteral("text"), fr.text());
            r.insert(QStringLiteral("bold"), f.fontWeight() >= QFont::DemiBold);
            r.insert(QStringLiteral("italic"), f.fontItalic());
            r.insert(QStringLiteral("strike"), f.fontStrikeOut());
            r.insert(QStringLiteral("code"), f.boolProperty(InlineCode));
            r.insert(QStringLiteral("link"), f.isAnchor() ? f.anchorHref() : QString());
            runs.append(r);
        }
    }
    doc.undo();
    for (QTextBlock blk = doc.begin(); blk.isValid(); blk = blk.next())
        undone.append(blk.text());
    QJsonObject out;
    out.insert(QStringLiteral("result"), result);
    out.insert(QStringLiteral("blocks"), blocks);
    out.insert(QStringLiteral("runs"), runs);
    out.insert(QStringLiteral("undone"), undone);
    out.insert(QStringLiteral("word"), QJsonArray {wa, wb});
    return dup(QString::fromUtf8(QJsonDocument(out).toJson(QJsonDocument::Compact)));
}

extern "C" void ost_rich_free(char *s) noexcept
{
    std::free(s);
}

// ---- Chips: Intelligent call delegation's Custom instructions show the
// people in them as Teams' pills (an uneditable inline span: a call or
// contact-card icon and the name). Each is one object character in the
// plain-text box whose format carries the person; its room in the line is
// the pill's size (given by QML, which measures the name), and QML draws
// the pill over that room (ost_rich_chip_boxes). ----
namespace {

enum : int {
    ChipObject = QTextFormat::UserObject + 1,
    ChipKind = QTextFormat::UserProperty + 20, // "route" | "contact"
    ChipName,
    ChipMri,
    ChipTenant,
    ChipWidth, // the pill and its 2 px margins
    ChipHeight,
};

// The room a chip takes; QML draws it (nothing is painted here).
class ChipHandler : public QObject, public QTextObjectInterface
{
public:
    explicit ChipHandler(QObject *parent)
        : QObject(parent)
    { }
    // (No moc here: the interface cast registerHandler makes is answered
    // by hand.)
    void *qt_metacast(const char *name) override
    {
        if (name && !std::strcmp(name, qobject_interface_iid<QTextObjectInterface *>()))
            return static_cast<QTextObjectInterface *>(this);
        return QObject::qt_metacast(name);
    }
    QSizeF intrinsicSize(QTextDocument *, int, const QTextFormat &f) override
    {
        return QSizeF(f.doubleProperty(ChipWidth), f.doubleProperty(ChipHeight));
    }
    void drawObject(QPainter *, const QRectF &, QTextDocument *, int, const QTextFormat &) override { }
};

// The box the helper sits in, its document with the chip handler.
QTextDocument *chipDocument(void *helper)
{
    QQuickItem *edit = receivedEdit(helper);
    auto *qdoc = edit ? edit->property("textDocument").value<QQuickTextDocument *>() : nullptr;
    QTextDocument *doc = qdoc ? qdoc->textDocument() : nullptr;
    if (doc && !doc->documentLayout()->handlerForObject(ChipObject))
        doc->documentLayout()->registerHandler(ChipObject, new ChipHandler(doc));
    return doc;
}

QTextCharFormat chipFormat(const QJsonObject &c)
{
    QTextCharFormat f;
    f.setObjectType(ChipObject);
    f.setProperty(ChipKind, c.value(QStringLiteral("kind")).toString());
    f.setProperty(ChipName, c.value(QStringLiteral("name")).toString());
    f.setProperty(ChipMri, c.value(QStringLiteral("mri")).toString());
    f.setProperty(ChipTenant, c.value(QStringLiteral("tenantId")).toString());
    f.setProperty(ChipWidth, c.value(QStringLiteral("w")).toDouble());
    f.setProperty(ChipHeight, c.value(QStringLiteral("h")).toDouble());
    // Centred on the line (Teams' vertical-align: middle; QML places the
    // pill itself).
    f.setVerticalAlignment(QTextCharFormat::AlignMiddle);
    return f;
}

bool isChip(const QTextCharFormat &f)
{
    return f.objectType() == ChipObject;
}

} // namespace

// Fill the (plain-text) box with `parts_json`: [{text} | {kind, name, mri,
// tenantId, w, h}], as one undo step.
extern "C" void ost_rich_chips_load(void *helper, const char *parts_utf8) noexcept
{
    QTextDocument *doc = chipDocument(helper);
    if (!doc)
        return;
    const QJsonArray parts = QJsonDocument::fromJson(QByteArray(parts_utf8)).array();
    QTextCursor c(doc);
    c.beginEditBlock();
    c.select(QTextCursor::Document);
    c.removeSelectedText();
    const QTextCharFormat plain = c.charFormat();
    for (const auto &v : parts) {
        const QJsonObject o = v.toObject();
        if (o.contains(QStringLiteral("text")))
            c.insertText(o.value(QStringLiteral("text")).toString(), plain);
        else
            c.insertText(QString(QChar::ObjectReplacementCharacter), chipFormat(o));
    }
    c.endEditBlock();
}

// Put a chip in place of `from`..`to` (the "@" it came from), with a space
// after it, and return the position after the space.
extern "C" int ost_rich_chip_insert(void *helper, int from, int to, const char *chip_utf8) noexcept
{
    QTextDocument *doc = chipDocument(helper);
    if (!doc)
        return -1;
    const QJsonObject chip = QJsonDocument::fromJson(QByteArray(chip_utf8)).object();
    QTextCursor c(doc);
    const int last = doc->characterCount() - 1;
    c.setPosition(qBound(0, from, last));
    c.setPosition(qBound(0, to, last), QTextCursor::KeepAnchor);
    c.beginEditBlock();
    const QTextCharFormat plain = c.charFormat().objectType() == ChipObject ? QTextCharFormat() : c.charFormat();
    c.insertText(QString(QChar::ObjectReplacementCharacter), chipFormat(chip));
    c.insertText(QStringLiteral(" "), plain);
    c.endEditBlock();
    return c.position();
}

// The text as Teams stores it: each chip as <route|contact name="…"
// mri="…" tenantId="…">, paragraphs as "\n"; an object character that
// isn't a chip (pasted) is left out.
extern "C" char *ost_rich_chips_raw(void *helper) noexcept
{
    QTextDocument *doc = chipDocument(helper);
    if (!doc)
        return dup(QString());
    QString out;
    for (QTextBlock b = doc->begin(); b.isValid(); b = b.next()) {
        if (b != doc->begin())
            out += QLatin1Char('\n');
        for (auto it = b.begin(); !it.atEnd(); ++it) {
            const QTextFragment fr = it.fragment();
            const QString t = fr.text();
            const QTextCharFormat f = fr.charFormat();
            for (const QChar ch : t) {
                if (ch != QChar::ObjectReplacementCharacter) {
                    out += ch;
                } else if (isChip(f)) {
                    QString name = f.stringProperty(ChipName);
                    name.remove(QLatin1Char('"'));
                    out += QStringLiteral("<%1 name=\"%2\" mri=\"%3\" tenantId=\"%4\">")
                                   .arg(f.stringProperty(ChipKind), name, f.stringProperty(ChipMri),
                                        f.stringProperty(ChipTenant));
                }
            }
        }
    }
    return dup(out);
}

// Where each chip sits, for QML to draw it: JSON [{pos, kind, name, x,
// base, w, h}] in the box's coordinates (x: the left of its room, base: its
// line's baseline).
extern "C" char *ost_rich_chip_boxes(void *helper) noexcept
{
    QTextDocument *doc = chipDocument(helper);
    if (!doc)
        return dup(QStringLiteral("[]"));
    QAbstractTextDocumentLayout *layout = doc->documentLayout();
    QJsonArray out;
    for (QTextBlock b = doc->begin(); b.isValid(); b = b.next()) {
        const QRectF bounds = layout->blockBoundingRect(b);
        const QTextLayout *tl = b.layout();
        if (!tl)
            continue;
        for (auto it = b.begin(); !it.atEnd(); ++it) {
            const QTextFragment fr = it.fragment();
            if (!isChip(fr.charFormat()))
                continue;
            const QTextCharFormat f = fr.charFormat();
            for (int i = 0; i < fr.length(); ++i) {
                const int pos = fr.position() + i;
                const QTextLine line = tl->lineForTextPosition(pos - b.position());
                if (!line.isValid())
                    continue;
                QJsonObject o;
                o.insert(QStringLiteral("pos"), pos);
                o.insert(QStringLiteral("kind"), f.stringProperty(ChipKind));
                o.insert(QStringLiteral("name"), f.stringProperty(ChipName));
                o.insert(QStringLiteral("x"), bounds.x() + line.cursorToX(pos - b.position()));
                o.insert(QStringLiteral("base"), bounds.y() + line.y() + line.ascent());
                o.insert(QStringLiteral("w"), f.doubleProperty(ChipWidth));
                o.insert(QStringLiteral("h"), f.doubleProperty(ChipHeight));
                out.append(o);
            }
        }
    }
    return dup(QString::fromUtf8(QJsonDocument(out).toJson(QJsonDocument::Compact)));
}
