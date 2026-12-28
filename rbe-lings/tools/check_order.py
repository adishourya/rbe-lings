#!/usr/bin/env python3
"""Looks for things that are used before they're taught, in chapters 1 to 16 (those whose title
starts with a number up to LAST).

Each feature below names the page that teaches it. Code on earlier pages, in earlier exercises and in
their solutions may not use it. Comments and texts in quotes don't count. A pattern can't see
everything, so this finds slips; it doesn't replace reading the course in order.

usage: python3 tools/check_order.py
"""
import re, sys, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LAST = 16

FEATURES = [  # name, pattern, page that teaches it (None: not taught yet)
    ("variables", r"\blet\b", "1_values/03_variables.md"),
    ("mut", r"\bmut\b", "1_values/03_variables.md"),
    ("types", r":\s*(i|u|f)\d+", "1_values/04_numbers.md"),
    ("as", r"\bas (i|u|f)(\d+|size)", "1_values/05_converting_numbers.md"),
    ("bool, char", r"\b(true|false|bool|char)\b", "1_values/06_text_and_truth.md"),
    ("&& ||", r"&&|\|\|", "1_values/06_text_and_truth.md"),
    ("const", r"\bconst\b", "1_values/08_same_name_again.md"),
    ("functions", r"\bfn (?!main\b)\w", "2_functions/01_functions.md"),
    ("if", r"\b(if|else)\b", "2_functions/02_if.md"),
    ("while, loop", r"\b(while|loop|break|continue)\b", "2_functions/03_loops.md"),
    ("for", r"\bfor\b", "2_functions/04_for.md"),
    ("ranges", r"\.\.", "2_functions/04_for.md"),
    ("_", r"\b_\b", "2_functions/04_for.md"),
    ("arrays", r"[\[\]]", "2_functions/05_several_values.md"),
    ("tuples", r"let \(|(?<=[a-z)])\.\d\b|-> \(", "2_functions/05_several_values.md"),
    ("return", r"\breturn\b", "2_functions/06_leaving_early.md"),
    ("mod, pub, ::", r"\b(mod|pub)\b|::", "3_several_files/01_modules.md"),
    ("mod file", r"\bmod \w+;", "3_several_files/02_own_file.md"),
    ("use", r"\buse\b", "3_several_files/03_use.md"),
    ("crate, super", r"\b(crate|super)::", "3_several_files/04_from_file_to_file.md"),
    ("String", r"\bString\b|\bformat!|\.push_str|\.to_uppercase", "4_ownership/01_string.md"),
    ("clone", r"\.clone\(", "4_ownership/03_moving.md"),
    ("&", r"(?<!&)&(?!&)", "4_ownership/05_borrowing.md"),
    ("&mut, *", r"&mut\b|(?<=\s)\*\w", "4_ownership/06_changing_borrowed.md"),
    ("&str, slices", r"&str\b|&\[|&\w+\[", "4_ownership/14_slices.md"),
    ("struct", r"\bstruct\b", "5_structs/01_structs.md"),
    ("attributes, derive", r"#!?\[", "5_structs/02_printing_copying.md"),
    ("impl, self", r"\b(impl|self)\b", "5_structs/03_methods.md"),
    ("Self", r"\bSelf\b", "5_structs/04_new.md"),
    ("tuple struct", r"\bstruct \w+(<\w+>)?\(", "5_structs/06_newtypes.md"),
    ("enum, match", r"\b(enum|match)\b", "6_enums/01_enums.md"),
    ("Option", r"\b(Option|Some|None)\b", "6_enums/03_option.md"),
    ("if let, unwrap_or", r"\bif let\b|\} else \{\s*return|\.unwrap_or\(|\.is_some\(|\.is_none\(", "6_enums/04_if_let.md"),
    ("pattern with ..", r"\w+ \{[^{}\n]*\.\. \}", "6_enums/05_patterns.md"),
    ("Vec", r"\bVec\b|vec!|\.push\(|\.get\(", "7_collections/01_vec.md"),
    ("enumerate, iter", r"\.(enumerate|iter|iter_mut)\(", "7_collections/02_going_through.md"),
    ("while let, sort", r"\bwhile let\b|\.(pop|sort|reverse|insert|remove|contains)\(", "7_collections/03_changing_lists.md"),
    ("chars, split", r"\.(chars|split|split_whitespace|split_once|lines|trim|starts_with|replace)\(", "7_collections/04_letters_and_words.md"),
    ("HashMap", r"\bHashMap\b|\.entry\(", "7_collections/05_hashmap.md"),
    ("panic, expect, unwrap", r"\bpanic!|\.(unwrap|expect)\(\)?", "8_errors/01_two_kinds.md"),
    ("Result, parse", r"\b(Result|Ok|Err)\b|\.parse\b|\.try_into\(", "8_errors/02_result.md"),
    ("?", r"\)\?|\w\?[;.,)]", "8_errors/03_question_mark.md"),
    ("tests", r"\b(debug_)?assert(_eq|_ne)?!|cfg\(test", "9_libraries/01_tests.md"),
    ("Display, trait impl", r"\bimpl [\w:<>]+ for\b|\bfmt::|\.to_string\(|\bwrite!", "10_traits/01_display.md"),
    ("trait", r"\btrait\b|&impl\b", "10_traits/03_your_own_trait.md"),
    ("more derives", r"\b(PartialOrd|Ord|Hash|Default|Copy|Eq)\b", "10_traits/04_derive.md"),
    ("From, Into, FromStr", r"\b(From|Into|FromStr)\b|\.into\(|\btype \w+", "10_traits/05_from.md"),
    ("operators", r"\b(Add|Sub|Mul|AddAssign)\b", "10_traits/06_operators.md"),
    ("generics", r"\bfn \w+<[A-Z]|\bimpl<[A-Z]", "11_generic_code/01_generic_functions.md"),
    ("where", r"\bwhere\b", "11_generic_code/03_bounds.md"),
    ("lifetimes", r"'[a-z]\w*\b(?!')", "12_lifetimes/01_which_one.md"),
    ("closures", r"[(,=]\s*(move )?\|[^|=\n]*\|(?!\|)", "13_iterators/01_closures.md"),
    ("iterator chains", r"\.(map|filter|collect|sum|into_iter)\b", "13_iterators/02_iterators.md"),
    ("more adapters", r"\.(zip|take_while|skip|fold|any|all|find|position|windows|filter_map|copied)\(", "13_iterators/03_toolbox.md"),
    ("Fn traits", r"\bFn(Mut|Once)?\(", "13_iterators/04_taking_closures.md"),
    ("Iterator", r"\bIterator\b", "13_iterators/05_your_own_iterator.md"),
    ("Box", r"\bBox\b|\.take\(\)", "14_pointers/01_box.md"),
    ("dyn", r"\bdyn\b", "14_pointers/02_dyn.md"),
    ("Drop", r"\bDrop\b|\bdrop\(", "14_pointers/03_drop.md"),
    ("Rc", r"\bRc\b", "14_pointers/04_rc.md"),
    ("RefCell", r"\b(RefCell|Weak|borrow_mut|Cell)\b", "14_pointers/05_refcell.md"),
    ("Error, map_err", r"\bError\b|\.map_err\(", "14_pointers/06_error_types.md"),
    ("threads", r"\bthread\b", "15_threads_files/01_threads.md"),
    ("channels", r"\bmpsc\b", "15_threads_files/02_channels.md"),
    ("Arc, Mutex", r"\b(Arc|Mutex)\b", "15_threads_files/03_shared.md"),
    ("files", r"\bfs::|\bio::|\bFile::", "15_threads_files/04_files.md"),
    ("args, Command", r"\benv::args|\bCommand\b|\beprintln!", "15_threads_files/05_programs.md"),
    ("macro_rules", r"\bmacro_rules!", "16_macros_unsafe/01_macros.md"),
    ("unsafe", r"\bunsafe\b|\*const\b", "16_macros_unsafe/02_unsafe.md"),
    ("extern", r"\bextern\b", "16_macros_unsafe/03_c.md"),
    ("async", r"\basync\b|\.await\b", "16_macros_unsafe/04_async.md"),
]
# What a page may use on purpose before it's taught, because the page itself explains it there.
ALLOWED = {
    ("4_ownership/give_and_take", "&"),
    ("4_ownership/array_moves_whole", "&str, slices"),
    ("4_ownership/13a_growing.md", "&str, slices"),
    ("4_ownership/18a_all_pointers.md", "Box"),
    ("4_ownership/18a_all_pointers.md", "Rc"),
}


def plain(code):
    code = re.sub(r'"(\\.|[^"\\])*"', '""', code, flags=re.S)
    code = re.sub(r"'(\\.|[^'\\])'", "' '", code)
    return re.sub(r"//.*", "", code)


def main():
    course = tomllib.loads((ROOT / "course.toml").read_text())
    info = {e["name"]: e for e in tomllib.loads((ROOT / "info.toml").read_text())["exercises"]}
    steps = []
    for chapter in course["chapter"]:
        number = chapter["title"].split(" ")[0]
        if number.isdigit() and int(number) <= LAST:
            steps += [next(iter(s.items())) for s in chapter["steps"]]
    place = {value: i for i, (_, value) in enumerate(steps)}
    problems = []
    for i, (kind, value) in enumerate(steps):
        if kind == "lesson":
            text = (ROOT / "lessons" / value).read_text()
            name, codes = value, re.findall(r"```rust[^\n]*\n(.*?)^```", text, re.S | re.M)
        else:
            e = info[value]
            name = f"{e['dir']}/{value}"
            files = [f"{value}/{f}" for f in e["files"]] if "files" in e else [f"{value}.rs"]
            files = [f for f in files if f.endswith(".rs")]
            codes = [(ROOT / top / e["dir"] / f).read_text() for top in ("exercises", "solutions") for f in files]
        for code in map(plain, codes):
            for feature, pattern, page in FEATURES:
                found = re.search(pattern, code)
                if found and (page is None or place[page] > i) and (name, feature) not in ALLOWED:
                    line = code[: found.start()].count("\n") + 1
                    problems.append(f"{name}: uses `{feature}` too early: {code.splitlines()[line - 1].strip()}")
    print("\n".join(dict.fromkeys(problems)) or f"✓ {len(steps)} steps, nothing used before it's taught")
    return bool(problems)


sys.exit(main())
