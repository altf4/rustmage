//! Source-level tripwires for the legality contract. The rules tests measure
//! actual work. This complements them by examining paths no fixture exercises.
//! See docs/legality.md for the limits of syntactic call resolution.
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use syn::visit::{self, Visit};

#[derive(Default)]
struct Body {
    file: String,
    name: String,
    method: bool,
    arity: usize,
    executes: bool,
    calls: Vec<(String, bool, bool, usize)>,
    nested: Vec<usize>,
    prohibited: BTreeSet<String>,
}

#[derive(Default)]
struct Code {
    file: String,
    bodies: Vec<Body>,
    current: Option<usize>,
    game: bool,
    unmetered: BTreeSet<String>,
}

impl Code {
    fn parse(&mut self, file: &str, source: &str) {
        self.file = file.to_owned();
        let parsed = syn::parse_file(source).unwrap_or_else(|error| panic!("{file}: {error}"));
        self.visit_file(&parsed);
    }

    fn function(&mut self, sig: &syn::Signature, block: &syn::Block) {
        let method = sig.receiver().is_some();
        let index = self.bodies.len();
        self.bodies.push(Body {
            file: self.file.clone(),
            name: sig.ident.to_string(),
            arity: sig.inputs.len() - usize::from(method),
            method,
            // Resolving a committed event or reseeding a fork can resume
            // another program. Keep mutable planners and visitors in scope.
            executes: self.game
                && sig
                    .receiver()
                    .is_some_and(|r| matches!(r.kind, syn::ReceiverKind::Reference(_, _, Some(_))))
                && !self.file.starts_with("engine_auto_tap")
                && !self.file.contains("funding")
                && !sig.ident.to_string().starts_with("visit_"),
            ..Body::default()
        });
        let parent = self.current.replace(index);
        if let Some(scope) = parent {
            // Two different local helpers can both be named "visit".
            // Treat lexical nesting as an edge even when global name
            // resolution cannot identify the particular declaration.
            self.bodies[scope].nested.push(index);
        }
        self.visit_block(block);
        self.current = parent;
    }

    fn call(&mut self, ident: &syn::Ident, local: bool, method: bool, arity: usize) {
        let Some(index) = self.current else {
            return;
        };
        let name = ident.to_string();
        if self.bodies[index].name == "observe"
            && (name.ends_with("_fundable") || name == "visit_effect_mana_choices")
        {
            self.bodies[index]
                .prohibited
                .insert(format!("repeated menu check: {name}"));
        }
        if matches!(
            name.as_str(),
            "sort"
                | "sort_by"
                | "sort_by_key"
                | "sort_by_cached_key"
                | "sort_unstable"
                | "sort_unstable_by"
                | "sort_unstable_by_key"
                | "permutations"
                | "combinations"
                | "combinations_with_replacement"
                | "powerset"
                | "multi_cartesian_product"
                | "cartesian_product"
        ) {
            self.bodies[index].prohibited.insert(name.clone());
        }
        self.bodies[index].calls.push((name, local, method, arity));
    }

    fn issues(&self) -> BTreeSet<String> {
        // Only resolve calls unambiguously. A method on another type with the
        // same name is common in the borrowed CharacteristicWorld interfaces.
        let mut names: BTreeMap<(&str, bool, usize), Vec<usize>> = BTreeMap::new();
        for (i, f) in self.bodies.iter().enumerate() {
            names
                .entry((&f.name, f.method, f.arity))
                .or_default()
                .push(i);
        }
        let mut errors = self.unmetered.clone();
        let mut edges = vec![Vec::new(); self.bodies.len()];
        for (i, f) in self.bodies.iter().enumerate() {
            if f.executes {
                continue;
            }
            edges[i].extend_from_slice(&f.nested);
            for (name, local, method, arity) in &f.calls {
                if *local && name == &f.name && *method == f.method && *arity == f.arity {
                    edges[i].push(i);
                } else if let Some(&[to]) = names
                    .get(&(name.as_str(), *method, *arity))
                    .map(Vec::as_slice)
                    // A child receiver can continue the very same search.
                    // Qualified free calls can refer to generated functions.
                    && (i != to || *method)
                {
                    edges[i].push(to);
                }
            }
        }
        // Check every helper, including new files and private local functions.
        // Kosaraju's two iterative passes visit every call edge twice.
        let mut reverse = vec![Vec::new(); edges.len()];
        let mut seen = vec![false; edges.len()];
        let mut order = Vec::new();
        for (i, f) in self.bodies.iter().enumerate() {
            if !f.executes && !f.prohibited.is_empty() {
                errors.insert(format!("{}::{} uses {:?}", f.file, f.name, f.prohibited));
            }
            for &to in &edges[i] {
                reverse[to].push(i);
            }
            if !seen[i] {
                seen[i] = true;
                let mut stack = vec![(i, edges[i].as_slice())];
                while let Some((at, pending)) = stack.pop() {
                    if let Some((&next, rest)) = pending.split_first() {
                        stack.push((at, rest));
                        if !std::mem::replace(&mut seen[next], true) {
                            stack.push((next, edges[next].as_slice()));
                        }
                    } else {
                        order.push(at);
                    }
                }
            }
        }
        let mut component = vec![usize::MAX; edges.len()];
        for i in order.into_iter().rev() {
            if component[i] != usize::MAX {
                continue;
            }
            component[i] = i;
            let mut stack = vec![i];
            while let Some(at) = stack.pop() {
                for &from in &reverse[at] {
                    if component[from] == usize::MAX {
                        component[from] = i;
                        stack.push(from);
                    }
                }
            }
        }
        for (i, f) in self.bodies.iter().enumerate() {
            for &from in &reverse[i] {
                if component[from] == component[i] {
                    errors.insert(format!(
                        "{}::{} calls itself via {}",
                        f.file, f.name, self.bodies[from].name
                    ));
                }
            }
        }
        errors
    }
}

// A field added to a snapshot should not silently bypass charging as
// soon as a helper accepts a slice. Inspect through Option, Box and arrays.
#[derive(Default)]
struct HasRawVec(bool);
impl<'ast> Visit<'ast> for HasRawVec {
    fn visit_path_segment(&mut self, part: &'ast syn::PathSegment) {
        self.0 |= part.ident == "Vec";
        visit::visit_path_segment(self, part);
    }
}

fn candidate_check(name: &str) -> bool {
    name.starts_with("visit_")
        || name.starts_with("can_")
        || [
            "_candidate",
            "_candidates",
            "_choice",
            "_choices",
            "_fundable",
            "_available",
            "_payable",
        ]
        .iter()
        .any(|suffix| name.ends_with(suffix))
}

fn metered_membership(receiver: &syn::Expr) -> bool {
    let syn::Expr::Call(call) = receiver else {
        return false;
    };
    let syn::Expr::Path(path) = &*call.func else {
        return false;
    };
    let mut parts = path.path.segments.iter().rev();
    parts.next().is_some_and(|part| part.ident == "rows")
        && parts
            .next()
            .is_some_and(|part| part.ident == "legality_work")
}

impl<'ast> Visit<'ast> for Code {
    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        if (self.file == "engine.rs"
            && (item.ident == "State" || item.ident == "PlayerState" || item.ident == "Object"))
            || (self.file == "engine_roles.rs" && item.ident == "RoleState")
        {
            for field in &item.fields {
                let mut raw = HasRawVec::default();
                raw.visit_type(&field.ty);
                if raw.0 {
                    self.unmetered.insert(format!(
                        "{}::{} contains unmetered Vec. Use legality_work::Rows or SharedVec",
                        item.ident,
                        field.ident.as_ref().unwrap()
                    ));
                }
            }
        }
        visit::visit_item_struct(self, item);
    }
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let game = matches!(&*item.self_ty, syn::Type::Path(p)
    if p.path.segments.last().is_some_and(|s| s.ident == "Game" || s.ident == "State"));
        let previous = std::mem::replace(&mut self.game, game);
        visit::visit_item_impl(self, item);
        self.game = previous;
    }
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.function(&f.sig, &f.block);
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.function(&f.sig, &f.block);
    }
    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        if let Some(block) = &f.default {
            self.function(&f.sig, block);
        }
    }
    fn visit_expr_while(&mut self, expr: &'ast syn::ExprWhile) {
        // A resizable worklist can reintroduce a search without using
        // the call stack. The two formula walks and the second pass over
        // an existing dependency graph consume each input edge once.
        if let Some(index) = self.current
            && let syn::Expr::Let(condition) = &*expr.cond
            && let syn::Expr::MethodCall(call) = &*condition.expr
            && matches!(
                call.method.to_string().as_str(),
                "pop" | "pop_back" | "pop_front"
            )
        {
            let body = &mut self.bodies[index];
            if !matches!(
                (body.file.as_str(), body.name.as_str()),
                ("engine_scalar_x.rs", "add_scalar_x_cuts")
                    | ("engine_nonmana_x.rs", "affine_x")
                    | ("engine_ability_order.rs", "next_effect")
            ) {
                body.prohibited.insert("worklist loop".to_owned());
            }
        }
        visit::visit_expr_while(self, expr);
    }
    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        if let syn::Expr::Path(p) = &*c.func
            && let Some(segment) = p.path.segments.last()
        {
            self.call(
                &segment.ident,
                p.path.segments.len() == 1 || p.path.segments[0].ident == "Self",
                false,
                c.args.len(),
            );
        }
        visit::visit_expr_call(self, c);
    }
    fn visit_expr_method_call(&mut self, c: &'ast syn::ExprMethodCall) {
        // A list of earlier choices can grow with the board. Index it
        // before emitting actions instead of rescanning it for every row.
        // Range membership (including numeric declarations) is constant.
        if c.method == "contains"
            && let Some(i) = self.current
            && candidate_check(&self.bodies[i].name)
            && !metered_membership(&c.receiver)
            && !matches!(&*c.receiver, syn::Expr::Paren(p) if matches!(&*p.expr,syn::Expr::Range(_)))
            && c.args
                .first()
                .is_some_and(|a| matches!(a, syn::Expr::Reference(_)))
        {
            self.bodies[i]
                .prohibited
                .insert("unchecked slice membership in the action loop".to_owned());
        }
        let local = matches!(&*c.receiver,syn::Expr::Path(p) if p.path.is_ident("self"));
        self.call(&c.method, local, true, c.args.len());
        visit::visit_expr_method_call(self, c);
    }
}

fn scan(root: &Path) -> BTreeSet<String> {
    let mut code = Code::default();
    for (directory, prefix) in [
        ("src", ""),
        ("funding/src", "funding/"),
        ("card-types/src", "card-types/"),
        ("actions/src", "actions/"),
    ] {
        let base = root.join(directory);
        let mut directories = vec![base.clone()];
        while let Some(current) = directories.pop() {
            for entry in std::fs::read_dir(current).unwrap() {
                let entry = entry.unwrap();
                let path = entry.path();
                if entry.file_type().unwrap().is_dir() {
                    directories.push(path);
                } else if path.extension().is_some_and(|ext| ext == "rs") {
                    let file = path
                        .strip_prefix(&base)
                        .unwrap()
                        .to_str()
                        .unwrap()
                        .replace('\\', "/");
                    code.parse(
                        &format!("{prefix}{file}"),
                        &std::fs::read_to_string(&path).unwrap(),
                    );
                }
            }
        }
    }
    // A source audit can pass even if the public API no longer enters
    // the shared allowance. Keep the boundaries and precharges explicit
    // so that a refactor which drops a guard requires a review here.
    const REQUIRED: &[(&str, &str, &str)] = &[
        ("engine_ability_order.rs", "apply_layer_six", "product"),
        ("engine_ability_world.rs", "attachment_sources", "rows"),
        ("engine_ability_world.rs", "static_sources", "rows"),
        ("engine_auto_tap.rs", "auto_tap_branch", "check_work"),
        ("engine_continuous_control.rs", "controllers", "product"),
        (
            "engine_counter_removal.rs",
            "counter_removal_domain",
            "check_work",
        ),
        ("engine_funding.rs", "attachment_sources", "rows"),
        ("engine_funding.rs", "from_game_with_convoke", "charge"),
        (
            "engine_funding.rs",
            "reachable_with_completion",
            "during_visit",
        ),
        (
            "engine_funding.rs",
            "visit_distinct_actions",
            "during_visit",
        ),
        ("engine_funding.rs", "mana_moves_for", "during_visit"),
        ("engine.rs", "visit_actions_at", "during_visit"),
        (
            "engine_entry_devour.rs",
            "entry_devour_candidates",
            "reserved_objects",
        ),
        ("engine_entry_exiles.rs", "entry_exile_candidates", "insert"),
        ("engine_funding.rs", "mana_payment_domain", "check_work"),
        ("engine_funding.rs", "object", "charge"),
        ("engine_funding.rs", "reachable_with_completion", "charge"),
        ("engine_funding.rs", "static_sources", "rows"),
        ("engine_linear.rs", "order", "charge"),
        ("engine_mana_lots.rs", "mana_lot_spend_range", "check_work"),
        ("engine_mana_output.rs", "mana_split_choice", "check_work"),
        ("engine_scalar_x.rs", "x_choice", "check_work"),
        (
            "engine_source_counter_cost.rs",
            "source_counter_choice",
            "check_work",
        ),
        (
            "engine_target_allocations.rs",
            "target_amount_choice",
            "check_work",
        ),
        ("engine_crew.rs", "crew_choice", "choice_hint"),
        ("engine_saddle.rs", "saddle_choice", "choice_hint"),
        ("engine_teamwork.rs", "teamwork_choice", "choice_hint"),
        ("engine_convoke.rs", "convoke_choice", "choice_hint"),
        ("engine_improvise.rs", "improvise_choice", "choice_hint"),
        ("engine_delve.rs", "delve_choice", "choice_hint"),
        ("engine_waterbend.rs", "waterbend_choice", "choice_hint"),
        ("engine_hand_choices.rs", "hand_choice_view", "choice_hint"),
        (
            "engine_library_selection.rs",
            "library_selection_view",
            "choice_hint",
        ),
        ("engine_entry_devour.rs", "entry_devour_view", "choice_hint"),
        ("engine_entry_exiles.rs", "entry_exile_view", "choice_hint"),
        (
            "engine_milled_selection.rs",
            "milled_selection_view",
            "choice_hint",
        ),
        (
            "engine_effect_choices.rs",
            "effect_choice_view",
            "choice_hint",
        ),
        ("engine_waterbend.rs", "creature_tap_payment", "choice_hint"),
        (
            "engine_entry_devour.rs",
            "entry_replacement_entrant_view",
            "choice_hint",
        ),
        ("engine_legality_work.rs", "choice_hint", "check_work"),
        ("engine_legality_work.rs", "choice_hint", "during_visit"),
        ("engine.rs", "apply_transaction_with_taps", "check_work"),
        ("engine.rs", "observe", "collect_actions"),
        ("engine.rs", "collect_actions", "check_work"),
        ("engine.rs", "damage_assignment_range", "check_work"),
        ("engine.rs", "indexed_action", "check_work"),
        ("engine.rs", "visit_actions_at", "charge"),
        ("shared_vec.rs", "deref", "charge"),
        ("shared_vec.rs", "index", "rows_read"),
        ("shared_vec.rs", "deref_mut", "charge"),
        ("shared_vec.rs", "eq", "charge"),
        ("shared_vec.rs", "iter", "charge"),
        ("shared_vec.rs", "as_slice", "charge"),
        ("shared_vec.rs", "contains", "as_slice"),
        ("engine_ability_evaluation.rs", "entry", "entry_rows"),
        (
            "engine_ability_evaluation.rs",
            "ordered_card_row",
            "by_card",
        ),
        (
            "engine_ability_evaluation.rs",
            "copy_recipe_row",
            "ordered_card_row",
        ),
        (
            "engine_ability_evaluation.rs",
            "named_counter_row",
            "ordered_card_row",
        ),
        ("engine_ability_evaluation.rs", "crewed", "exact_member"),
        ("engine_legality_work.rs", "deref", "charge"),
        ("engine_legality_work.rs", "index", "rows_read"),
        ("engine_legality_work.rs", "deref_mut", "charge"),
        ("engine_legality_work.rs", "eq", "charge"),
        ("engine_legality_work.rs", "clone", "charge"),
        ("engine_mana_lots.rs", "available", "charge"),
        ("engine_mana_lots.rs", "mana_lots", "rows"),
        ("engine_replacements.rs", "remaining_self_effects", "insert"),
        (
            "engine_replacements.rs",
            "visit_replacement_actions",
            "remaining_self_effects",
        ),
        (
            "engine_funding_tap_trace.rs",
            "validates",
            "visit_requested_actions",
        ),
    ];
    let mut issues = code.issues();
    for &(file, function, hook) in REQUIRED {
        if !code.bodies.iter().any(|f| {
            f.file == file && f.name == function && f.calls.iter().any(|(name, ..)| name == hook)
        }) {
            issues.insert(format!("{file}::{function} must call {hook}"));
        }
    }
    issues
}

#[test]
fn payment_and_legality_kernels_have_no_search_cycles_or_unbounded_sorts() {
    // The Rust parser also handles generated, deeply nested pattern matches
    // on Windows, where the default test thread stack is small.
    let issues = std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(|| scan(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine")))
        .unwrap()
        .join()
        .unwrap();
    assert!(
        issues.is_empty(),
        "Check docs/legality.md\n{}",
        issues.into_iter().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn nested_state_vectors_and_new_legality_visitors_cannot_hide_unmetered_scans() {
    let mut code = Code::default();
    code.parse(
        "engine.rs",
        r#"
        struct State { paid: Option<Box<Vec<Ref>>>, orders: [std::vec::Vec<u32>; 2] }
        struct PlayerState { library: Vec<CardId> }
        struct Object { selected: Box<Vec<u32>> }
        fn visit_new_step() { if prior.contains(&id) { emit(id) } }
        fn alternate_fundable() { votes.contains(&id) }
        fn some_candidate() { ids.contains(&id) }
    "#,
    );
    code.parse("engine_roles.rs", "struct RoleState { attached: Vec<Id> }");
    let issues = code.issues();
    assert_eq!(
        issues
            .iter()
            .filter(|x| x.contains("unmetered Vec"))
            .count(),
        5,
        "{issues:?}"
    );
    assert_eq!(
        issues
            .iter()
            .filter(|x| x.contains("unchecked slice membership"))
            .count(),
        3,
        "{issues:?}"
    );
    let mut bounded = Code::default();
    bounded.parse(
        "engine.rs",
        r#"
        struct State { paid: Option<Box<legality_work::Rows<Ref>>>, orders: SharedVec<u32> }
        fn visit_new_step() { if legality_work::rows(&prior).contains(&id) { emit(id) } }
    "#,
    );
    assert!(bounded.issues().is_empty());
}

#[test]
fn a_new_branch_of_the_shared_menu_must_index_prior_choices() {
    let mut code = Code::default();
    code.parse(
        "engine.rs",
        r#"impl Game{
        fn visit_unfiltered_actions(&self) {
            for card in self.hand.iter(){
                if self.chosen.contains(&card) {continue;}
            }
        }
            fn observe(&self) {
                if self.mode_choice_fundable(0) {emit();}
            }
    }"#,
    );
    let issues = code.issues();
    assert!(
        issues
            .iter()
            .any(|issue| issue.contains("unchecked slice membership")),
        "{issues:?}"
    );
    assert!(
        issues
            .iter()
            .any(|issue| issue.contains("repeated menu check")),
        "{issues:?}"
    );
    let mut indexed = Code::default();
    indexed.parse("engine.rs",r#"impl Game{
        fn visit_unfiltered_actions(&self){
            if (minimum..=maximum).contains(&value) && chosen.contains(linear::identity(Some(object))) {emit();}
        }
    }"#);
    assert!(indexed.issues().is_empty());
}

#[test]
fn new_search_helpers_and_hidden_callback_sorts_are_detected() {
    let mut code = Code::default();
    code.parse(
        "unfamiliar.rs",
        r#"
        impl Game {
            fn finish_event(&mut self) { self.finish_event() }
            fn visit_alternative(&mut self) { self.visit_alternative() }
        }
        "#,
    );
    assert!(code.bodies[0].executes, "event continuation");
    code.parse(
        "engine_funding_x.rs",
        r#"
        fn funding() { fn nested() { nested(); } nested(); }
        fn first() { second(); }
        fn second() { first(); }
        impl Game {
            fn available(&self) { self.available() }
            fn propose(&self) { self.visit(|items| items.sort_unstable_by_key(key)); }
        }
        fn unrelated() { let example = "unrelated()"; }
        fn later(){ first_helper(); }
        impl Game { fn check_plan(&mut self){self.check_plan();} }
        fn via_collection(){while let Some(state)=work.pop(){work.extend(state.next());}}
        impl Choice { fn search(&self){ self.child.search(); } }
        fn subset(){candidates.iter().powerset();}
        fn duplicate() { }
    "#,
    );
    code.parse(
        "other.rs",
        "fn can_cast(){ fn duplicate(){duplicate();} inner(); } fn first_helper(){later();} fn inner(){ values.sort(); }",
    );
    let issues = code.issues();
    assert_eq!(issues.len(), 14, "{issues:?}");
    for name in [
        "visit_alternative",
        "nested",
        "first",
        "second",
        "available",
        "propose",
        "via_collection",
        "search",
        "subset",
        "inner",
        "duplicate",
        "later",
        "first_helper",
        "check_plan",
    ] {
        assert!(
            issues
                .iter()
                .any(|issue| issue.contains(&format!("::{name} ")))
        );
    }
}
