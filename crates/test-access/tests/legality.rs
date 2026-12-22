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
    calls: Vec<(String, bool)>,
    nested: Vec<usize>,
    prohibited: BTreeSet<String>,
}

#[derive(Default)]
struct Code {
    file: String,
    bodies: Vec<Body>,
    current: Option<usize>,
}

impl Code {
    fn parse(&mut self, file: &str, source: &str) {
        self.file = file.to_owned();
        let parsed = syn::parse_file(source).unwrap_or_else(|error| panic!("{file}: {error}"));
        self.visit_file(&parsed);
    }

    fn function(&mut self, name: &syn::Ident, block: &syn::Block, method: bool) {
        let index = self.bodies.len();
        self.bodies.push(Body {
            file: self.file.clone(),
            name: name.to_string(),
            method,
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

    fn call(&mut self, ident: &syn::Ident, local: bool) {
        let Some(index) = self.current else {
            return;
        };
        let name = ident.to_string();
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
        self.bodies[index].calls.push((name, local));
    }

    fn issues(&self) -> BTreeSet<String> {
        // Only resolve calls unambiguously. A method on another type with the
        // same name is common in the borrowed CharacteristicWorld interfaces.
        let mut names: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for (i, f) in self.bodies.iter().enumerate() {
            names.entry(&f.name).or_default().push(i);
        }
        let mut errors = BTreeSet::new();
        let mut edges = vec![Vec::new(); self.bodies.len()];
        for (i, f) in self.bodies.iter().enumerate() {
            edges[i].extend_from_slice(&f.nested);
            for (name, local) in &f.calls {
                if *local && name == &f.name {
                    edges[i].push(i);
                } else if let Some(&[to]) = names.get(name.as_str()).map(Vec::as_slice) {
                    let target = &self.bodies[to];
                    // Dynamic dispatch into unrelated rule execution is not
                    // a proven call edge. Follow same-file helpers and calls
                    // between legality modules with unambiguous names.
                    if (i != to || !f.method)
                        && (target.file == f.file || monitored(&target.file, &target.name))
                    {
                        edges[i].push(to);
                    }
                }
            }
        }
        // Include helpers without a special name in the same source file.
        let mut covered = vec![false; edges.len()];
        let mut work: Vec<_> = self
            .bodies
            .iter()
            .enumerate()
            .filter(|(_, f)| monitored(&f.file, &f.name))
            .map(|(i, _)| i)
            .collect();
        while let Some(i) = work.pop() {
            if std::mem::replace(&mut covered[i], true) {
                continue;
            }
            work.extend_from_slice(&edges[i]);
        }
        // Iterative reachability catches mutual recursion across files.
        let mut visited = vec![usize::MAX; edges.len()];
        for (start, f) in self.bodies.iter().enumerate() {
            if !covered[start] {
                continue;
            }
            if !f.prohibited.is_empty() {
                errors.insert(format!("{}::{} uses {:?}", f.file, f.name, f.prohibited));
            }
            let mut work = vec![start];
            visited[start] = start;
            while let Some(i) = work.pop() {
                for &to in &edges[i] {
                    if to == start {
                        errors.insert(format!(
                            "{}::{} calls itself via {}",
                            f.file, f.name, self.bodies[i].name
                        ));
                    } else if visited[to] != start {
                        visited[to] = start;
                        work.push(to);
                    }
                }
            }
        }
        errors
    }
}

impl<'ast> Visit<'ast> for Code {
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.function(&f.sig.ident, &f.block, false);
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.function(&f.sig.ident, &f.block, true);
    }
    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        if let Some(block) = &f.default {
            self.function(&f.sig.ident, block, true);
        }
    }
    fn visit_expr_while(&mut self, expr: &'ast syn::ExprWhile) {
        // A resizable worklist can reintroduce a search without using the
        // call stack. Only exclude walks over the existing printed expression.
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
                ("engine_scalar_x.rs", "add_scalar_x_cuts") | ("engine_nonmana_x.rs", "affine_x")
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
            );
        }
        visit::visit_expr_call(self, c);
    }
    fn visit_expr_method_call(&mut self, c: &'ast syn::ExprMethodCall) {
        let local = matches!(&*c.receiver,syn::Expr::Path(p) if p.path.is_ident("self"));
        self.call(&c.method, local);
        visit::visit_expr_method_call(self, c);
    }
}

fn monitored(file: &str, name: &str) -> bool {
    file.starts_with("funding/")
        || [
            "engine_funding",
            "engine_search.rs",
            "engine_auto_tap",
            "engine_cast_payments",
            "engine_activations",
            "engine_cast_rollback_mana",
            "engine_equip_costs",
            "engine_self_granted_activations",
            "engine_borrowed_activations",
            "engine_combat",
            "engine_attack",
            "engine_source_counter",
            "engine_defilers",
            "engine_target_",
            "engine_crew",
            "engine_counter_",
            "engine_tax",
            "engine_equipment",
            "engine_modal",
            "engine_zone_search",
            "engine_mana",
            "engine_cast_timing",
            "engine_cast_permissions",
            "engine_cast_routes",
            "engine_cast_cost",
            "engine_evidence",
            "engine_kicker",
            "engine_command",
            "engine_action",
            "engine_library_selection",
            "engine_card_search",
            "engine_land_play",
            "engine_hand_size",
            "engine_entries",
            "engine_entry_choices",
            "engine_ordinary_mana",
            "engine_block",
            "engine_combat_restrictions",
            "engine_cast_cost_planning",
            "engine_target_costs",
            "engine_variable_costs",
            "engine_additional_costs",
            "engine_convoke",
            "engine_harmonize",
            "engine_mana_",
            "engine_counter_removal",
            "engine_behold",
            "engine_craft",
            "engine_targeting",
            "engine_zone_replacements",
            "engine_life_gain",
            "engine_spell_costs",
            "engine_activation_target_costs",
            "engine_scalar_x",
            "engine_nonmana_x",
            "engine_source_counter_cost",
            "engine_improvise",
            "engine_delve",
            "engine_waterbend",
            "engine_resolution_mana",
            "engine_characteristic_query",
            "engine_characteristic_layers",
            "engine_tap_mana",
            "engine_payment",
            "engine_forag",
            "engine_stat_values",
            "engine_combat_allocations",
        ]
        .iter()
        .any(|prefix| file.starts_with(prefix))
        || [
            "fundable",
            "payment",
            "any_leaf",
            "can_activate",
            "can_attack",
            "can_block",
            "alternative_cost",
            "representatives",
            "can_pay",
            "mana_output",
            "sacrifice_candidates",
            "afford",
            "check_",
            "eligib",
            "visit_",
            "guard_available",
            "_legal",
            "_available",
            "_payable",
            "counter_outcomes",
            "can_fund",
            "can_cast",
            "legal_action",
            "proposable",
            "available_target",
            "target_completion",
            "requirements",
            "declaration",
            "assign_block",
            "choice_fundable",
            "amounts",
            "price_bands",
            "intervals",
            "add_exclusive_masks",
            "kind_timeline",
            "basic_land_timeline",
            "hand_entry_order_for",
            "chosen_source_objects",
            "face_down_exile_links",
            "face_down_exile_counters",
            "activation_cost",
            "activation_target",
            "payment_rows",
            "payable_in",
            "projected_",
            "_funding",
            "mana_moves",
            "_domain",
            "auto_tap",
        ]
        .iter()
        .any(|part| name.contains(part))
}

fn scan(root: &Path) -> BTreeSet<String> {
    let mut code = Code::default();
    for (directory, prefix) in [("src", ""), ("funding/src", "funding/")] {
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
    code.issues()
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
fn new_search_helpers_and_hidden_callback_sorts_are_detected() {
    let mut code = Code::default();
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
        fn via_collection(){while let Some(state)=work.pop(){work.extend(state.next());}}
        fn subset(){candidates.iter().powerset();}
        fn duplicate() { }
    "#,
    );
    code.parse(
        "other.rs",
        "fn can_cast(){ fn duplicate(){duplicate();} inner(); } fn inner(){ values.sort(); }",
    );
    let issues = code.issues();
    assert_eq!(issues.len(), 9, "{issues:?}");
    for name in [
        "nested",
        "first",
        "second",
        "available",
        "propose",
        "via_collection",
        "subset",
        "inner",
        "duplicate",
    ] {
        assert!(
            issues
                .iter()
                .any(|issue| issue.contains(&format!("::{name} ")))
        );
    }
}
