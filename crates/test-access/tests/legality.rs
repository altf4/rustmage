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
    appends: BTreeSet<String>,
    scans: BTreeSet<String>,
}

#[derive(Default)]
struct Code {
    file: String,
    bodies: Vec<Body>,
    current: Option<usize>,
    game: bool,
    unmetered: BTreeSet<String>,
    priority_variants: BTreeSet<String>,
    priority_matches: BTreeSet<String>,
    // Follow fields across private helper types, including enum payloads.
    table_roots: BTreeSet<String>,
    table_links: BTreeMap<String, BTreeSet<String>>,
    raw_tables: BTreeMap<String, BTreeSet<String>>,
    in_loop: usize,
}

// These tables have fixed input domains independent of the number of
// objects, effect copies or mana units. Keep the exception specific to a
// single list. A new list in the same function still gets checked.
fn fixed_domain(f: &Body, local: &str) -> bool {
    matches!(
        (f.file.as_str(), f.name.as_str(), local),
        // One printed definition, or the immutable catalogue.
        ("card_mana_symbols.rs","printed_cost" | "phyrexian_payment_options","expanded")
        | ("engine_paradigm.rs","possible_paradigm_name","names")
        | ("engine_declared_attack_history.rs","guard","result")
        | ("engine_card_quantities.rs","read_counter_amount" | "read_counter_kinds","kinds")
        // Five color bits, FOLLOWUP_LIMIT and MAX_CLASSES.
        | ("funding/auto_tap.rs","solve","reservations" | "targets")
        | ("funding/units.rs","classify","classes")
    )
}

impl Code {
    fn parse(&mut self, file: &str, source: &str) {
        self.file = file.to_owned();
        let parsed = syn::parse_file(source).unwrap_or_else(|error| panic!("{file}: {error}"));
        self.visit_file(&parsed);
    }
    fn table_field(&mut self, owner: &str, field: &str, ty: &syn::Type) {
        let mut uses = TableUses::default();
        uses.visit_type(ty);
        if uses.0.contains("Vec") {
            self.raw_tables
                .entry(owner.to_owned())
                .or_default()
                .insert(field.to_owned());
        }
        self.table_links
            .entry(owner.to_owned())
            .or_default()
            .extend(uses.0);
    }
    fn check_tables(&self, errors: &mut BTreeSet<String>) {
        let mut seen = BTreeSet::new();
        let mut todo: Vec<_> = self.table_roots.iter().collect();
        while let Some(name) = todo.pop() {
            if !seen.insert(name) {
                continue;
            }
            if let Some(fields) = self.raw_tables.get(name) {
                for field in fields {
                    errors.insert(format!("{name}::{field} contains unmetered Vec. Use legality_work::Rows or SharedVec"));
                }
            }
            if let Some(types) = self.table_links.get(name) {
                todo.extend(types);
            }
        }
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
                // Applying a payment on a preview branch still belongs to
                // the single auto-tap request. Check its receipt loops too.
                && !matches!(sig.ident.to_string().as_str(),
                "spend_mana_for"|"apply_mana_lot_choice"|"add_tap_bonus_lots"|"record_declared_blockers")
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
        for missing in self.priority_variants.difference(&self.priority_matches) {
            errors.insert(format!(
                "Game::priority_card must handle {missing} for raw validation"
            ));
        }
        self.check_tables(&mut errors);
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
            if !f.executes {
                for name in f.appends.intersection(&f.scans) {
                    if fixed_domain(f, name) {
                        continue;
                    }
                    errors.insert(format!(
                        "{}::{} scans growing collection {name} inside a loop",
                        f.file, f.name
                    ));
                }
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
struct TableUses(BTreeSet<String>);
impl<'ast> Visit<'ast> for TableUses {
    fn visit_path_segment(&mut self, part: &'ast syn::PathSegment) {
        self.0.insert(part.ident.to_string());
        visit::visit_path_segment(self, part);
    }
}

fn local_name(expr: &syn::Expr) -> Option<String> {
    match expr {
        syn::Expr::Path(path) => path.path.get_ident().map(ToString::to_string),
        syn::Expr::Field(field) => {
            let syn::Member::Named(name) = &field.member else {
                return None;
            };
            let root = local_name(&field.base)?;
            Some(format!("{root}.{name}"))
        }
        _ => None,
    }
}

fn candidate_check(name: &str) -> bool {
    name.starts_with("visit_")
        || name == "target_clause"
        || name == "resolution_target_relations_hold"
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
    fn visit_item_type(&mut self, item: &'ast syn::ItemType) {
        if !matches!(item.vis, syn::Visibility::Public(_)) {
            self.table_field(&item.ident.to_string(), "alias", &item.ty);
        }
        visit::visit_item_type(self, item);
    }
    fn visit_item_enum(&mut self, item: &'ast syn::ItemEnum) {
        let name = item.ident.to_string();
        let root = name == "Pending";
        if root {
            self.table_roots.insert(name.clone());
        }
        if root || !matches!(item.vis, syn::Visibility::Public(_)) {
            for variant in &item.variants {
                for field in &variant.fields {
                    self.table_field(&name, &variant.ident.to_string(), &field.ty);
                }
            }
        }
        visit::visit_item_enum(self, item);
    }
    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        let name = item.ident.to_string();
        let root = name.ends_with("State")
            || name.ends_with("Selection")
            || matches!(
                name.as_str(),
                "Object"
                    | "AbilityEvaluation"
                    | "LayerSixResult"
                    | "LayerSixObject"
                    | "DonorInventory"
                    | "DonorInventories"
                    | "Announcement"
                    | "CrewPayment"
                    | "SaddlePayment"
                    | "SaddleHistory"
                    | "DeclaredAttackHistory"
                    | "ExileZeroUses"
                    | "SearchChoice"
                    | "LegendarySplitSearch"
                    | "ResolutionCostChoices"
                    | "ActivationCostReductions"
                    | "AttackEnlist"
                    | "CastRollback"
                    | "CostContext"
                    | "DamageChoice"
                    | "DamageHistory"
                    | "EffectChoice"
                    | "EntryBatch"
                    | "EntryMove"
                    | "EntryProjection"
                    | "LibraryChoice"
                    | "LifePaymentReceipt"
                    | "ManaEvent"
                    | "ManaTapReceipt"
                    | "OutsideHandEvent"
                    | "PlayerTurnCastGrants"
                    | "Resolution"
                    | "ResolutionFacts"
                    | "SpendChoice"
                    | "SpendRequest"
                    | "TapBonusChoice"
                    | "TapBonusOutput"
                    | "TargetingLki"
                    | "TurnEventHistory"
            );
        if root {
            self.table_roots.insert(name.clone());
        }
        // Public observations promise Vec to clients. Their callers must
        // charge borrowed slices explicitly. Private records have no such
        // constraint, even when their names do not end in State.
        let shared = self.file == "shared_vec.rs" && name == "SharedVec";
        if !shared && (root || !matches!(item.vis, syn::Visibility::Public(_))) {
            for field in &item.fields {
                // These private vectors store the compressed numerical
                // index itself. Its generic value types remain in the walk.
                if self.file == "engine_linear.rs"
                    && field.ident.as_ref().is_some_and(|id| {
                        name == "IdIndex" && id == "nodes" || name == "IdMap" && id == "values"
                    })
                {
                    continue;
                }
                self.table_field(
                    &name,
                    &field
                        .ident
                        .as_ref()
                        .map_or_else(|| "tuple".to_owned(), ToString::to_string),
                    &field.ty,
                );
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
    fn visit_expr_for_loop(&mut self, expr: &'ast syn::ExprForLoop) {
        self.in_loop += 1;
        visit::visit_expr_for_loop(self, expr);
        self.in_loop -= 1;
    }
    fn visit_expr_loop(&mut self, expr: &'ast syn::ExprLoop) {
        self.in_loop += 1;
        visit::visit_expr_loop(self, expr);
        self.in_loop -= 1;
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
        self.in_loop += 1;
        visit::visit_expr_while(self, expr);
        self.in_loop -= 1;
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

    fn visit_pat_struct(&mut self, pat: &'ast syn::PatStruct) {
        if self
            .current
            .is_some_and(|i| self.bodies[i].name == "priority_card")
            && pat
                .path
                .segments
                .first()
                .is_some_and(|s| s.ident == "Action")
            && let Some(name) = pat.path.segments.last()
        {
            self.priority_matches.insert(name.ident.to_string());
        }
        visit::visit_pat_struct(self, pat);
    }
    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        if node.path.is_ident("define_actions") {
            // The shared priority visitor skips all other cards for a raw
            // proposal. Omitting a new variant makes an offered move fail
            // on replay. Other pending decisions have their own validators.
            let variants = node
                .parse_body_with(
                    syn::punctuated::Punctuated::<syn::Variant, syn::Token![,]>::parse_terminated,
                )
                .expect("parse the action vocabulary");
            for variant in variants {
                let name = variant.ident.to_string();
                if !variant.fields.is_empty()
                    && [
                        "Announce",
                        "Play",
                        "Activate",
                        "Cast",
                        "Begin",
                        "Tap",
                        "AttemptHidden",
                    ]
                    .iter()
                    .any(|&prefix| name.starts_with(prefix))
                    && !matches!(
                        name.as_str(),
                        "AnnounceSelectedOutsidePermanent"
                            | "AnnounceSelectedOutsideSpell"
                            | "BeginOnBattlefield"
                            | "CastExiledDuringResolution"
                            | "CastRevealedDuringResolution"
                            | "CastFreeDuringResolution"
                            | "PlayResolutionLandBack"
                    )
                {
                    self.priority_variants.insert(name);
                }
            }
        }
        if node.path.segments.last().is_some_and(|s| s.ident == "vec")
            && let Some(i) = self.current
            && let Ok(count) = node.parse_body_with(|input: syn::parse::ParseStream<'_>| {
                input.parse::<syn::Expr>()?;
                input.parse::<syn::Token![;]>()?;
                input.parse::<syn::Expr>()
            })
            && !matches!(count, syn::Expr::Lit(_))
        {
            let f = &self.bodies[i];
            // The separate funding crate initializes its cursors once
            // per fixed-size follow-up alternative. It does not borrow
            // the engine's private work scope.
            let draft = f.file == "funding/auto_tap.rs"
                && f.name == "new"
                && matches!(&count,syn::Expr::MethodCall(c) if c.method=="len"
            && matches!(local_name(&c.receiver).as_deref(),Some("inventory.sources"|"inventory.buckets")));
            if !(draft || f.file == "engine_legality_work.rs" && f.name == "table") {
                self.unmetered.insert(format!("{}::{} creates an unmetered variable-length table. Reserve the allocation with legality_work::table",f.file,f.name));
            }
        }
        visit::visit_macro(self, node);
    }

    fn visit_expr_field(&mut self, field: &'ast syn::ExprField) {
        if let Some(i) = self.current {
            let body = &mut self.bodies[i];
            if body.file == "engine_inherited_activations.rs"
                && matches!(
                    body.name.as_str(),
                    "effect_changes_abilities"
                        | "has_activation"
                        | "has_printed_activation"
                        | "has_copiable_activation"
                        | "grant_has_activation"
                        | "borrowed_activation"
                        | "self_activation"
                )
                && matches!(&field.member, syn::Member::Named(name) if name == "borrowed" || name == "self_granted")
            {
                body.prohibited
                    .insert("dependency checks must use indexed activation kinds".to_owned());
            }
        }
        visit::visit_expr_field(self, field);
    }

    fn visit_expr_method_call(&mut self, c: &'ast syn::ExprMethodCall) {
        if let Some(i) = self.current
            && matches!(c.method.to_string().as_str(), "resize" | "resize_with")
        {
            let f = &mut self.bodies[i];
            if f.file != "engine_legality_work.rs" || f.name != "grow_with" {
                f.prohibited
                    .insert("dynamic table resize outside legality_work::grow_with".into());
            }
        }
        if let Some(i) = self.current
            && candidate_check(&self.bodies[i].name)
            && matches!(
                c.method.to_string().as_str(),
                "iter" | "iter_mut" | "clone" | "to_vec"
            )
            && matches!(&*c.receiver,syn::Expr::Field(field) if matches!(&field.member,syn::Member::Named(ident) if ident=="targets"))
        {
            self.bodies[i]
                .prohibited
                .insert("unchecked scan of a variable target list".to_owned());
        }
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
        if let Some(i) = self.current {
            let body = &mut self.bodies[i];
            if matches!(
                c.method.to_string().as_str(),
                "iter" | "iter_mut" | "contains"
            ) && let syn::Expr::Index(index) = &*c.receiver
                && let syn::Expr::Range(range) = &*index.index
                && range.start.is_none()
                && range
                    .end
                    .as_deref()
                    .is_some_and(|end| !matches!(end, syn::Expr::Lit(_)))
            {
                body.prohibited
                    .insert("unmetered scan of a variable prefix".to_owned());
            }
            if self.in_loop != 0 {
                if c.method == "push"
                    && let Some(name) = local_name(&c.receiver)
                {
                    body.appends.insert(name);
                }
                if matches!(
                    c.method.to_string().as_str(),
                    "any" | "all" | "find" | "position" | "rposition" | "find_map"
                ) && let syn::Expr::MethodCall(iter) = &*c.receiver
                    && (iter.method == "iter" || iter.method == "iter_mut")
                    && let Some(name) = local_name(&iter.receiver)
                {
                    body.scans.insert(name);
                }
                if c.method == "contains"
                    && let Some(name) = local_name(&c.receiver)
                {
                    body.scans.insert(name);
                }
            }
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
        (
            "engine_source_prevention.rs",
            "source_prevention_candidates",
            "matching_ids",
        ),
        ("engine_source_prevention.rs", "matching_ids", "get"),
        (
            "engine_untap_rules.rs",
            "untap_objects",
            "untap_step_blocked_objects",
        ),
        ("engine_untap_rules.rs", "other_untap_step_objects", "rows"),
        (
            "engine_untap_rules.rs",
            "prevent_next_controller_untaps",
            "order",
        ),
        (
            "engine_turn_facts.rs",
            "creatures_blocked_by_this_turn",
            "relation_reads",
        ),
        (
            "engine_ability_target_events.rs",
            "acquire_stack_target_set",
            "entry",
        ),
        (
            "engine_ability_target_events.rs",
            "acquire_stack_target_set",
            "relation_reads",
        ),
        (
            "engine_ability_evaluation.rs",
            "land_play_available",
            "current",
        ),
        (
            "engine_ability_evaluation.rs",
            "activation_locks",
            "current",
        ),
        (
            "engine_ability_evaluation.rs",
            "attachment_costs",
            "current",
        ),
        ("engine_ability_evaluation.rs", "convoke_grants", "current"),
        (
            "engine_ability_evaluation.rs",
            "static_combat_requirements",
            "current",
        ),
        (
            "engine_ability_evaluation.rs",
            "static_block_rules",
            "current",
        ),
        (
            "engine_ability_evaluation.rs",
            "activation_grants",
            "recipient_grants",
        ),
        (
            "engine_ability_evaluation.rs",
            "combat_grants",
            "recipient_grants",
        ),
        (
            "engine_ability_evaluation.rs",
            "recipient_grants",
            "current_owner",
        ),
        (
            "engine_ability_evaluation.rs",
            "meld_entry",
            "exact_reference_row",
        ),
        ("engine_ability_evaluation.rs", "devotion", "current"),
        (
            "engine_ability_evaluation.rs",
            "noncreature_artifact_mana_values",
            "current",
        ),
        (
            "engine_effect_choices.rs",
            "effect_picks",
            "resolution_library_search_prohibited",
        ),
        (
            "engine_entry_batch_triggers.rs",
            "freeze_entry_trigger_rules",
            "insert",
        ),
        (
            "engine_stack_copies.rs",
            "visit_retarget_actions",
            "visit_retarget_candidates",
        ),
        (
            "engine_untap_rules.rs",
            "start_untap_step_selection",
            "untap_step_blocked_objects",
        ),
        (
            "engine_simultaneous_scry.rs",
            "advance_simultaneous_scry",
            "place_library_bottom",
        ),
        (
            "engine_ability_evaluation.rs",
            "named_land_effects",
            "current",
        ),
        (
            "engine_ability_evaluation.rs",
            "named_land_effects",
            "during_visit",
        ),
        ("engine_subtypes.rs", "collect", "charge"),
        ("engine_subtypes.rs", "clear_times", "rows"),
        ("engine_subtypes.rs", "for_source", "rows"),
        (
            "engine_ability_evaluation.rs",
            "stack_target_matches",
            "get",
        ),
        (
            "engine_combat_restrictions.rs",
            "attack_requirement_count",
            "attacked",
        ),
        (
            "engine_combat_restrictions.rs",
            "can_declare_attacker",
            "static_combat_requirements",
        ),
        ("engine_combat_restrictions.rs", "new", "rows"),
        (
            "engine_combat_restrictions.rs",
            "new",
            "attack_keyword_bounds",
        ),
        (
            "engine_characteristic_query.rs",
            "attack_haste_sources",
            "index_contributors",
        ),
        (
            "engine_characteristic_query.rs",
            "attack_keyword_bounds",
            "rows",
        ),
        ("engine_combat_restrictions.rs", "new", "during_visit"),
        ("engine_combat_restrictions.rs", "new", "creature_kind"),
        (
            "engine_characteristic_query.rs",
            "possible_attached_haste",
            "attachments_for",
        ),
        (
            "engine_characteristic_query.rs",
            "indexed_attack_modification",
            "attachments_for",
        ),
        (
            "engine_characteristic_query.rs",
            "possible_haste_condition",
            "rows",
        ),
        (
            "engine_combat_menu.rs",
            "visit_attack_pairs",
            "permits_defender",
        ),
        ("engine_blocking.rs", "blocker_capacity", "step_guard"),
        (
            "engine_combat_restrictions.rs",
            "defender_attack_requirements",
            "relation_reads",
        ),
        (
            "engine_combat_restrictions.rs",
            "can_supply_large_defender_attack",
            "take",
        ),
        (
            "engine_funding_planner.rs",
            "obligations_met",
            "bounded_auto_resources",
        ),
        (
            "engine_auto_tap_limits.rs",
            "bounded_tap_interactions",
            "bounded_tap_context",
        ),
        (
            "engine_auto_tap_limits.rs",
            "bounded_payment_view",
            "small_battlefield",
        ),
        (
            "engine_auto_tap_limits.rs",
            "bounded_payment_view",
            "bounded_tap_context",
        ),
        (
            "engine_search_game.rs",
            "payment_frames",
            "bounded_payment_view",
        ),
        (
            "engine_auto_tap_limits.rs",
            "bounded_tap_context",
            "active_off_battlefield",
        ),
        (
            "engine_auto_tap_limits.rs",
            "bounded_auto_resources",
            "active_off_battlefield",
        ),
        ("engine_mana_lots.rs", "spend_mana_for", "insert"),
        ("engine_mana_lots.rs", "retain_inert_copy_sources", "order"),
        (
            "engine_mana_lots.rs",
            "spend_mana_for",
            "retain_inert_copy_sources",
        ),
        ("engine_turn_facts.rs", "record_declared_blockers", "order"),
        // A real replacement or a combat payment rechecks affordability
        // even when no action visitor is running.
        (
            "engine_funding_entries.rs",
            "current_cast_costs_fundable",
            "choice_hint",
        ),
        ("engine_funding.rs", "can_fund_room_unlock", "choice_hint"),
        ("engine_funding.rs", "plot_payment_fundable", "choice_hint"),
        (
            "engine_funding.rs",
            "combat_tax_fundable",
            "combat_tax_menu_fundable",
        ),
        (
            "engine_funding.rs",
            "combat_tax_menu_fundable",
            "choice_hint",
        ),
        (
            "engine_manifest.rs",
            "face_up_payment_fundable",
            "choice_hint",
        ),
        ("engine_companions.rs", "can_take_companion", "choice_hint"),
        (
            "engine_cast_rollback.rs",
            "finish_cast_rollback",
            "manual_only",
        ),
        (
            "engine_cast_rollback.rs",
            "capture_public_hand_exiles",
            "during_visit",
        ),
        (
            "engine_cast_rollback.rs",
            "restore_public_hand_knowledge",
            "cards",
        ),
        ("engine_manifest.rs", "restore_public_face_down", "objects"),
        ("engine_ability_evaluation.rs", "foretold", "by_card"),
        ("engine_ability_evaluation.rs", "plotted", "by_card"),
        (
            "engine_ability_evaluation.rs",
            "paid_contributor",
            "objects",
        ),
        ("engine_targeting.rs", "target_clause", "paid_contributor"),
        (
            "engine_power_up.rs",
            "entry_controller_this_turn",
            "entry_controller",
        ),
        (
            "engine_ability_evaluation.rs",
            "entry_controller",
            "exact_reference_row",
        ),
        (
            "engine_battlefield_groups.rs",
            "affect_battlefield_group",
            "during_visit",
        ),
        (
            "engine_targeting.rs",
            "target_clause",
            "entered_graveyard_from_battlefield",
        ),
        (
            "engine_ability_evaluation.rs",
            "entered_graveyard_from_battlefield",
            "exact_member",
        ),
        (
            "engine_stack_copies.rs",
            "stack_target_rule_matches",
            "rows",
        ),
        (
            "engine_stack_copies.rs",
            "stack_target_rule_matches",
            "stack_target_matches",
        ),
        ("engine_evidence.rs", "evidence_selection_total", "insert"),
        (
            "engine_graveyard_borrowing.rs",
            "rows_for_scope",
            "acquisition_history",
        ),
        (
            "engine_graveyard_borrowing.rs",
            "rows_for_scope",
            "graveyard_donors",
        ),
        (
            "engine_borrowed_activations.rs",
            "assign_slots",
            "borrowed_uses",
        ),
        ("engine_borrowed_activations.rs", "assign_slots", "slot"),
        (
            "engine_borrowed_activations.rs",
            "refreshed_slots",
            "insert",
        ),
        (
            "engine_borrowed_activations.rs",
            "visit_borrowed_activations",
            "requested",
        ),
        (
            "engine_borrowed_activations.rs",
            "visit_borrowed_activations",
            "graveyard_tap_key",
        ),
        (
            "engine_block_requirements.rs",
            "block_requirements_complete",
            "declaration_block_score",
        ),
        (
            "engine_block_requirements.rs",
            "block_requirements_complete",
            "best_lure_score",
        ),
        ("engine_block_requirements.rs", "best_lure_score", "order"),
        (
            "engine_block_requirements.rs",
            "mixed_lure_score",
            "from_pairs",
        ),
        (
            "engine_block_requirements.rs",
            "lure_assignment_score",
            "declaration_block_score",
        ),
        (
            "engine_block_requirements.rs",
            "free_required_block_available",
            "from_pairs",
        ),
        (
            "engine_effect_choices.rs",
            "ordered_permanent_candidate",
            "contains",
        ),
        (
            "engine_block_requirements.rs",
            "declaration_block_score",
            "table",
        ),
        (
            "engine_block_requirements.rs",
            "block_score",
            "combat_candidate",
        ),
        (
            "engine_combat_restrictions.rs",
            "attack_declaration_complete",
            "combat_candidate",
        ),
        (
            "engine_combat_restrictions.rs",
            "attack_declaration_complete",
            "attack_requirement_sources",
        ),
        (
            "engine_combat_menu.rs",
            "visit_attack_pairs",
            "check_attack_choice_now",
        ),
        (
            "engine_combat_menu.rs",
            "visit_attack_pairs",
            "attack_defenders",
        ),
        (
            "engine_combat_restrictions.rs",
            "attack_declaration_complete",
            "attack_defenders",
        ),
        (
            "engine_borrowed_activations.rs",
            "chosen_trigger_donor",
            "link_index",
        ),
        (
            "engine_borrowed_activations.rs",
            "has_shared_links",
            "link_index",
        ),
        ("engine_borrowed_activations.rs", "inventory", "link_index"),
        (
            "engine_borrowed_activations.rs",
            "assign_slots",
            "source_slots",
        ),
        ("engine_borrowed_activations.rs", "assign_slot", "rows"),
        ("engine_borrowed_activations.rs", "next_identity", "rows"),
        (
            "engine_borrowed_activations.rs",
            "assign_inherited_links",
            "rows",
        ),
        ("engine_borrowed_activations.rs", "remember_slot", "charge"),
        (
            "engine_temporary_copy.rs",
            "temporary_copy_row",
            "temporary_copy_by_reference",
        ),
        (
            "engine_ability_evaluation.rs",
            "temporary_copy_by_reference",
            "exact_reference_row",
        ),
        ("engine_linked_choices.rs", "hidden_exile", "exile_index"),
        (
            "engine_linked_choices.rs",
            "can_view_hideaway",
            "hidden_exile",
        ),
        (
            "engine_linked_choices.rs",
            "exiled_face_down",
            "hidden_exile",
        ),
        (
            "engine_linked_source_casts.rs",
            "linked_source_definition",
            "any_exile_link",
        ),
        (
            "engine_linked_source_casts.rs",
            "visit_linked_source_casts",
            "exile_index",
        ),
        (
            "engine_source_permissions.rs",
            "source_play_sources",
            "insert",
        ),
        ("engine_exile_allowances.rs", "contains", "exile_index"),
        (
            "engine_cast_origins.rs",
            "resolution_offer_spends_any_mana",
            "resolution_offers",
        ),
        (
            "engine_cast_origins.rs",
            "paid_resolution_reduction",
            "resolution_offers",
        ),
        (
            "engine_ability_evaluation.rs",
            "resolution_offers",
            "exact_member",
        ),
        ("engine_mana_lots.rs", "add_lot", "charge"),
        ("engine_next_entry_copies.rs", "applicable", "insert"),
        ("engine_next_entry_copies.rs", "current_index", "get"),
        ("engine_entry_copies.rs", "entry_copy_candidates", "insert"),
        ("engine_entry_copies.rs", "entry_copy_view", "choice_hint"),
        (
            "engine_entry_copies.rs",
            "entry_copy_candidates",
            "entry_candidate_ids",
        ),
        (
            "engine_entry_copies.rs",
            "entry_copy_view",
            "entry_copy_offer",
        ),
        ("engine_entries.rs", "aura_entry_candidates", "insert"),
        ("engine_entries.rs", "aura_entry_view", "choice_hint"),
        (
            "engine_entry_devour.rs",
            "entry_replacement_entrant_view",
            "batch_visibility",
        ),
        (
            "engine_entry_choices.rs",
            "entry_choice_view",
            "batch_visibility",
        ),
        ("engine_funding_units.rs", "unit_inventory", "capture"),
        ("engine_mana_lots.rs", "mana_tap_bonuses", "capture"),
        (
            "engine_connive.rs",
            "connive_replacements",
            "applied_printed",
        ),
        (
            "engine_funding.rs",
            "collect_mana_moves",
            "activation_keywords",
        ),
        ("engine_mana_lots.rs", "add_bonus_lots", "insert"),
        (
            "engine_funding.rs",
            "add_funding_tap_bonus",
            "add_bonus_lots",
        ),
        ("engine_ability_order.rs", "apply_layer_six", "product"),
        (
            "engine_ability_order.rs",
            "apply_layer_six",
            "receives_subtype_activation",
        ),
        ("engine_ability_order.rs", "ordered_for", "order"),
        ("engine_ability_order.rs", "record_ordinary", "charge"),
        (
            "engine_growth_cost.rs",
            "visit_controlled_activation_grants",
            "ordinary_grant",
        ),
        ("engine_growth_cost.rs", "visit", "first_for"),
        ("engine_growth_cost.rs", "visit", "order"),
        ("engine_growth_cost.rs", "visit", "controlled_grant_ready"),
        ("engine_ability_world.rs", "contributor_sources", "charge"),
        (
            "engine_ability_world.rs",
            "activation_prohibited",
            "contributor_sources",
        ),
        (
            "engine_ability_world.rs",
            "granted_mana_templates",
            "contributor_sources",
        ),
        (
            "engine_cast_origins.rs",
            "activation_spends_any_color",
            "contributor_sources",
        ),
        (
            "engine_activations.rs",
            "visit_activations",
            "unfunded_printed_activation",
        ),
        (
            "engine_funding.rs",
            "unfunded_printed_activation",
            "no_activation_mana",
        ),
        (
            "engine_funding.rs",
            "can_fund_for",
            "unfunded_priority_activation",
        ),
        (
            "engine_funding.rs",
            "unfunded_priority_activation",
            "no_activation_mana",
        ),
        (
            "engine_funding.rs",
            "no_activation_mana",
            "priority_sources",
        ),
        (
            "engine_funding.rs",
            "no_activation_mana",
            "no_mana_producers",
        ),
        ("engine_funding_sources.rs", "no_mana_producers", "rows"),
        (
            "engine_ability_order.rs",
            "apply_layer_six",
            "independent_grants",
        ),
        ("engine_ability_order.rs", "independent_grants", "order"),
        (
            "engine_ability_order.rs",
            "independent_keyword_readers",
            "order",
        ),
        (
            "engine_ability_order.rs",
            "apply_layer_six",
            "apply_shared_keywords",
        ),
        ("engine_ability_order.rs", "apply_shared_keywords", "rows"),
        ("engine_ability_order.rs", "apply_shared_keywords", "table"),
        (
            "engine_ability_order.rs",
            "apply_shared_keywords",
            "for_recipient",
        ),
        ("engine_ability_order.rs", "add", "grow_with"),
        (
            "engine_characteristic_query.rs",
            "self_grant_available",
            "has_self_grant",
        ),
        ("engine_ability_evaluation.rs", "has_self_grant", "contains"),
        (
            "engine_ability_evaluation.rs",
            "exile_permissions_for",
            "table",
        ),
        (
            "engine_exile.rs",
            "exile_free_permissions",
            "exile_permissions_for",
        ),
        (
            "engine_characteristic_query.rs",
            "build_stat_providers",
            "rows",
        ),
        (
            "engine_characteristic_query.rs",
            "build_stat_providers",
            "controlled_subtype_bonus",
        ),
        (
            "engine_ability_evaluation.rs",
            "face_down_row",
            "exact_reference_row",
        ),
        ("engine_legality_work.rs", "append_rows", "charge"),
        ("engine_legality_work.rs", "last_mut", "charge"),
        (
            "engine_granted_abilities.rs",
            "creature_event_grants",
            "rows",
        ),
        (
            "engine_programs.rs",
            "queue_trigger_with_batch_guards",
            "grant_available_at",
        ),
        (
            "engine_ability_evaluation.rs",
            "grant_available_at",
            "charge",
        ),
        ("engine_ability_evaluation.rs", "grant_available_at", "rows"),
        ("engine_copy_grant_origins.rs", "get", "get_or_init"),
        ("engine_linear.rs", "get", "charge"),
        ("engine_linear.rs", "insert", "charge"),
        (
            "engine_ability_evaluation.rs",
            "equipped_creature_bonus",
            "get",
        ),
        (
            "engine_inherited_activations.rs",
            "effect_changes_abilities",
            "has_activation",
        ),
        (
            "engine_inherited_activations.rs",
            "effect_changes_abilities",
            "self_activation",
        ),
        (
            "engine_inherited_activations.rs",
            "grant_has_activation",
            "borrowed_activation",
        ),
        (
            "engine_inherited_activations.rs",
            "has_printed_activation",
            "borrowed_activation",
        ),
        (
            "engine_inherited_activations.rs",
            "has_copiable_activation",
            "has_printed_activation",
        ),
        (
            "engine_inherited_activations.rs",
            "borrowed_activation",
            "get",
        ),
        ("engine_inherited_activations.rs", "self_activation", "get"),
        ("engine_ability_world.rs", "attachment_sources", "rows"),
        ("engine_ability_world.rs", "static_sources", "rows"),
        ("engine_auto_tap.rs", "auto_tap_branch", "check_work"),
        (
            "engine_auto_tap.rs",
            "build_auto_tap_branch",
            "bounded_tap_interactions",
        ),
        (
            "engine_auto_tap.rs",
            "build_auto_tap_branch",
            "during_visit",
        ),
        (
            "engine_auto_tap.rs",
            "auto_tap_inventory_world",
            "has_other_ability_effects",
        ),
        ("engine_continuous_control.rs", "controllers", "product"),
        (
            "engine_counter_removal.rs",
            "counter_removal_domain",
            "check_work",
        ),
        ("engine_funding.rs", "attachment_sources", "as_slice"),
        ("engine_enlist.rs", "payable", "cost_departures"),
        ("engine_enlist.rs", "payable", "rows"),
        ("engine_enlist.rs", "payable", "with_partner"),
        ("engine_enlist.rs", "with_partner", "cost_departures"),
        (
            "engine_enlist.rs",
            "with_partner",
            "can_release_contributor",
        ),
        (
            "engine_enlist.rs",
            "returning_enlist_candidate",
            "released_attack_cost_form",
        ),
        (
            "engine_enlist.rs",
            "returning_enlist_candidate",
            "with_enlist_entries",
        ),
        ("engine_enlist.rs", "with_enlist_entries", "rows"),
        ("engine_enlist.rs", "enlist_reservations", "rows"),
        (
            "engine_enlist.rs",
            "visit_enlist_actions",
            "enough_attack_returns",
        ),
        ("engine_enlist.rs", "returned_reservations", "get"),
        ("engine_enlist.rs", "returned_reservations", "rows"),
        (
            "engine_enlist.rs",
            "returned_reservations",
            "untapped_enlist_entry",
        ),
        ("engine_enlist.rs", "visit_forms", "returned_reservations"),
        ("engine_enlist.rs", "visit_forms", "charge"),
        ("engine_enlist.rs", "project_enlist_companions", "rows"),
        ("engine_enlist.rs", "visit_forms", "aura_host_test"),
        ("engine_enlist.rs", "split_hosts", "aura_hosts"),
        ("engine_enlist.rs", "split_hosts", "rows"),
        ("engine_entries.rs", "aura_hosts", "aura_host_test"),
        ("engine_entries.rs", "aura_host_test", "charge"),
        ("engine_funding.rs", "attack_return_aura_has_host", "charge"),
        ("engine_funding.rs", "enough_attack_returns", "rows"),
        (
            "engine_funding.rs",
            "enough_attack_returns",
            "enlist_contributors",
        ),
        (
            "engine_funding.rs",
            "enough_attack_returns",
            "returning_enlist_candidate",
        ),
        (
            "engine_funding.rs",
            "released_attack_cost_form",
            "replace_entry_controller",
        ),
        (
            "engine_funding.rs",
            "attack_return_aura_has_host",
            "in_world",
        ),
        (
            "engine_funding.rs",
            "visit_attack_returns",
            "cost_departures",
        ),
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
        (
            "engine_funding_sacrifice.rs",
            "visit_selected_sacrifice_mana",
            "during_visit",
        ),
        (
            "engine_funding_sacrifice.rs",
            "visit_nested_sacrifice_cost",
            "remaining_actions_manual",
        ),
        ("engine.rs", "visit_actions_at", "during_visit"),
        (
            "engine_entry_devour.rs",
            "entry_devour_candidates",
            "reserved_objects",
        ),
        ("engine_entry_exiles.rs", "entry_exile_candidates", "insert"),
        ("engine_funding.rs", "mana_payment_domain", "choice_hint"),
        // Projected objects use the metered index and exactly one row.
        ("engine_legality_work.rs", "get", "charge"),
        ("engine_legality_work.rs", "table", "charge"),
        ("engine_legality_work.rs", "grow_with", "charge"),
        (
            "engine_target_costs.rs",
            "costed_target_completion",
            "table",
        ),
        (
            "engine_effect_choices.rs",
            "effect_picks",
            "valid_library_target",
        ),
        ("engine_legality_work.rs", "get_mut", "charge"),
        (
            "engine_turn_facts.rs",
            "permanent_activated_this_turn",
            "activated",
        ),
        (
            "engine_turn_facts.rs",
            "permanent_blocked_this_turn",
            "blocked",
        ),
        ("engine_ability_evaluation.rs", "activated", "exact_member"),
        (
            "engine_ability_evaluation.rs",
            "player_damage_recipients",
            "current_owner",
        ),
        (
            "engine_ability_evaluation.rs",
            "player_damage_recipients",
            "entry",
        ),
        (
            "engine_targeting.rs",
            "target_clause",
            "player_damage_recipients",
        ),
        ("engine_ability_evaluation.rs", "blocked", "exact_member"),
        (
            "engine_ability_evaluation.rs",
            "blocked_this_combat",
            "exact_member",
        ),
        ("engine_funding.rs", "reachable_with_completion", "charge"),
        ("engine_funding.rs", "static_sources", "as_slice"),
        (
            "engine_funding_entries.rs",
            "commit_projected_entries",
            "include",
        ),
        (
            "engine_funding_entries.rs",
            "commit_projected_entries",
            "during_visit",
        ),
        ("engine_funding_entries.rs", "include", "insert"),
        ("engine_linear.rs", "order", "charge"),
        ("engine_mana_lots.rs", "mana_lot_spend_range", "check_work"),
        ("engine_mana_output.rs", "mana_split_choice", "check_work"),
        ("engine_scalar_x.rs", "x_choice", "choice_hint"),
        (
            "engine_source_counter_cost.rs",
            "source_counter_choice",
            "choice_hint",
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
        ("engine_replacements.rs", "needs_damage_order", "check_work"),
        (
            "engine_replacements.rs",
            "batch_damage_preventions",
            "entry",
        ),
        (
            "engine_replacements.rs",
            "recipient_shields_combat_only",
            "rows",
        ),
        (
            "engine_replacements.rs",
            "visit_replacement_actions",
            "offers_damage_event",
        ),
        (
            "engine_replacements.rs",
            "replacement_choice",
            "choice_hint",
        ),
        ("engine_zone_search.rs", "zone_search_view", "choice_hint"),
        (
            "engine_hand_library_search.rs",
            "hand_library_search_view",
            "choice_hint",
        ),
        (
            "engine_hand_library_search.rs",
            "visit_hand_library_search",
            "matches_indexed_filter",
        ),
        (
            "engine_legendary_split_search.rs",
            "legendary_candidates",
            "different",
        ),
        (
            "engine_legendary_split_search.rs",
            "visit_legendary_split_search",
            "chosen_indices",
        ),
        (
            "engine_legendary_split_search.rs",
            "legendary_split_view",
            "object_ref",
        ),
        // A player view must reuse the admitted prefix. A second,
        // unmetered candidate scan could repeat every funding check.
        (
            "engine_additional_costs.rs",
            "additional_cost_view",
            "listed_objects",
        ),
        ("engine_behold.rs", "behold_cost_view", "listed_objects"),
        ("engine_evidence.rs", "evidence_view", "listed_objects"),
        ("engine_forage.rs", "forage_view", "listed_objects"),
        (
            "engine_hand_choices.rs",
            "hand_choice_view",
            "listed_objects",
        ),
        (
            "engine_library_hand_exchange.rs",
            "hand_deployment_view",
            "listed_objects",
        ),
        (
            "engine_linked_choices.rs",
            "keep_types_view",
            "listed_objects",
        ),
        (
            "engine_return_attachment.rs",
            "equipment_attachment_view",
            "listed_objects",
        ),
        (
            "engine_library_hand_exchange.rs",
            "visit_hand_deployment",
            "objects",
        ),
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
            "engine_milled_selection.rs",
            "choose_exiled_lands_for_battlefield",
            "during_visit",
        ),
        ("engine_milled_selection.rs", "milled_candidates", "objects"),
        ("engine_processor.rs", "processor_cards", "rows"),
        ("engine_processor.rs", "processor_options", "during_visit"),
        ("engine_processor.rs", "available_piles", "order"),
        (
            "engine_ability_evaluation.rs",
            "colorless_creatures",
            "during_visit",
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
        ("engine.rs", "damage_assignment_range", "choice_hint"),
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
        (
            "engine_manifest.rs",
            "visit_face_up_actions",
            "face_down_permanent_row",
        ),
        (
            "engine_manifest.rs",
            "face_down_permanent_row",
            "face_down_row",
        ),
        (
            "engine_funding.rs",
            "projected_face_down_physical",
            "face_down_row",
        ),
        (
            "engine_ability_evaluation.rs",
            "face_down_row",
            "exact_reference_row",
        ),
        (
            "engine_ability_evaluation.rs",
            "provider_time",
            "exact_reference_row",
        ),
        (
            "engine_ability_evaluation.rs",
            "exact_reference_row",
            "insert",
        ),
        (
            "engine_characteristic_layers.rs",
            "land_type_grants",
            "rows",
        ),
        (
            "engine_subtypes.rs",
            "basic_land_timeline",
            "attached_objects",
        ),
        (
            "engine_characteristic_layers.rs",
            "land_type_grants",
            "identity",
        ),
        (
            "engine_characteristic_layers.rs",
            "nonland_color_time",
            "rows",
        ),
        (
            "engine_characteristic_layers.rs",
            "type_providers",
            "provider_time",
        ),
        ("engine_characteristic_layers.rs", "type_grants", "charge"),
        (
            "engine_characteristic_layers.rs",
            "kind_timeline",
            "type_grants",
        ),
        (
            "engine_characteristic_layers.rs",
            "kind_timeline",
            "first_type_times",
        ),
        (
            "engine_characteristic_layers.rs",
            "changed_subtypes",
            "first_type_times",
        ),
        (
            "engine_characteristic_layers.rs",
            "first_type_times",
            "order",
        ),
        (
            "engine_subtypes.rs",
            "nonbasic_land_type_setters",
            "type_providers",
        ),
        ("engine.rs", "observe", "during_visit"),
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
        (
            "engine_cast_route_costs.rs",
            "visit_graveyard_life_casts",
            "rows",
        ),
        (
            "engine_cast_route_costs.rs",
            "visit_graveyard_life_casts",
            "insert",
        ),
        // Index chosen names once, then price the actual proposed face.
        (
            "engine_spell_costs.rs",
            "collect_static_spell_taxes",
            "add_name",
        ),
        (
            "engine_spell_costs.rs",
            "spell_reduction_in_world",
            "spell_taxes",
        ),
        (
            "engine_spell_costs.rs",
            "spell_reduction_in_world",
            "matching",
        ),
        ("engine_spell_costs.rs", "matching", "name_keys"),
        (
            "engine_web_slinging.rs",
            "visit_paid_cast_alternative_face",
            "overload",
        ),
        // Each offer appends at most one face from the exact object's origin.
        // Individual halves and the fused face share the usual payment visitor.
        ("engine.rs", "visit_unfiltered_actions", "cast_faces"),
        (
            "engine_cast_permissions.rs",
            "visit_split_casts",
            "cast_faces",
        ),
        (
            "engine_cast_permissions.rs",
            "visit_limited_free_casts",
            "cast_faces",
        ),
        ("engine_cast_permissions.rs", "cast_faces", "fused_face"),
        (
            "engine_cast_permissions.rs",
            "paid_cast_faces",
            "fused_face",
        ),
        (
            "engine_cast_origins.rs",
            "visit_resolution_casts",
            "paid_cast_faces",
        ),
        (
            "engine_turn_cast_grants.rs",
            "visit_turn_free_casts",
            "cast_faces",
        ),
        (
            "engine_web_slinging.rs",
            "visit_paid_cast_alternatives",
            "paid_cast_faces",
        ),
        // The priority helpers run before the per-card loop. Checking a
        // Forest must not enumerate unrelated grants and graveyard cards.
        (
            "engine_cast_origins.rs",
            "visit_graveyard_permanent_plays",
            "priority_origin",
        ),
        (
            "engine_cast_origins.rs",
            "visit_graveyard_permanent_plays",
            "priority_graveyard_cards",
        ),
        (
            "engine_source_permissions.rs",
            "visit_source_graveyard_plays",
            "priority_origin",
        ),
        (
            "engine_source_permissions.rs",
            "visit_source_graveyard_plays",
            "priority_graveyard_cards",
        ),
        (
            "engine_library_top.rs",
            "visit_limited_library_top_casts",
            "priority_origin",
        ),
        (
            "engine_activation_target_costs.rs",
            "visit_target_cost_direct_actions",
            "candidate_fee",
        ),
        (
            "engine_target_costs.rs",
            "prepare_target_pricing",
            "candidate_fee",
        ),
        ("engine_target_costs.rs", "of", "battlefield_creature_types"),
    ];
    let mut issues = code.issues();
    assert!(
        code.priority_variants.contains("AnnounceCast"),
        "missing action vocabulary"
    );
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
fn private_tables_and_rescans_are_detected_outside_visit_functions() {
    let mut code = Code::default();
    code.parse(
        "engine_new_mechanic.rs",
        r#"
        struct NewState { links: Option<Box<std::vec::Vec<CardId>>>, next: Option<PhaseOfPlay> }
        enum PhaseOfPlay { Copy(Box<Preparation>), Many { jobs: SharedVec<CustomMechanic> } }
        struct Preparation { external: Vec<u64> }
        struct CustomMechanic { previous: Box<[Option<Vec<CardId>>; 2]> }
        struct CostSelection { chosen: Vec<Ref> }
        struct Announcement { pending: Option<Vec<Ref>> }
        struct LayerSixObject { inherited: Vec<Descriptor> }
        struct DonorInventory { borrowed: Option<Box<Vec<Descriptor>>> }
        struct AbilityEvaluation { bonuses: Vec<EquipmentBonus> }
        fn target_clause(){ contributors.contains(&object) }
        fn selection_total(){ selected[..index].contains(&id) }
        fn previous(){ rows[..*index].iter().any(|row|row.key==key) }
        fn sources(){
            let mut seen=Vec::new();
            for id in cards {
                if !seen.iter().any(|row|row==id){seen.push(id);}
            }
        }
        fn combine(){
            let mut amounts=Vec::new();
            for id in bonuses {
                if let Some(row)=amounts.iter_mut().find(|row|row.key==id){
                    row.credit();
                } else {amounts.push(id);}
            }
        }
        impl Game {
            fn spend_mana_for(&mut self) {
                let rows=&mut self.sources;
                for item in items {
                    if rows.iter_mut().find(|row|row.source==item).is_none() { rows.push(item) }
                }
            }
        }
        fn append_field() {
            for id in ids {if receipt.names.iter().all(|row|row.id!=id) {receipt.names.push(id);}}
        }
        enum Pending { Future { cards: Box<[Vec<CardId>;2]> } }
        fn indexed_effect_candidate(){ item.targets.iter().any(|t| t.object==Some(object)) }
        fn fee_resize(){ let mut fees=Vec::new(); fees.resize(n,None); }
        fn fee_slots(){ slots.resize_with(n,||None); }
        fn fee_table(){ let fees=vec![0;game.state.objects.len()]; }
        fn active_modes(){ let available=std::vec![[false;6];count]; }
        "#,
    );
    code.parse(
        "engine_inherited_activations.rs",
        r#"
        impl DonorInventory {
            fn grant_has_activation(&self) { self.borrowed.iter().any(eligible) }
            fn effect_changes_abilities(&self) { self.self_granted.iter().any(active) }
        }
    "#,
    );
    let issues = code.issues();
    for pattern in [
        "NewState::links",
        "CostSelection::chosen",
        "Announcement::pending",
        "DonorInventory::borrowed",
        "LayerSixObject::inherited",
        "AbilityEvaluation::bonuses",
        "grant_has_activation",
        "effect_changes_abilities",
        "target_clause",
        "selection_total",
        "previous",
        "sources",
        "combine",
        "spend_mana_for",
        "append_field",
        "indexed_effect_candidate",
        "fee_table",
        "fee_resize",
        "fee_slots",
        "active_modes",
        "Pending::Future",
        "Preparation::external",
        "CustomMechanic::previous",
    ] {
        assert!(
            issues.iter().any(|error| error.contains(pattern)),
            "missed {pattern} in {issues:?}"
        );
    }
    let mut safe = Code::default();
    safe.parse("engine_test.rs",r#"
        enum Pending{ Future{ cards:Box<[legality_work::Rows<CardId>;2]> } }
        fn prepare() {
            let fees = legality_work::table(0, game.state.objects.len());
            legality_work::grow_with(&mut slots, n, || None);
            let counts = vec![[0; 6]; 2];
        }
        fn indexed_effect_candidate(){picks.member(object)}
        struct NewState { links: Option<Box<legality_work::Rows<Ref>>>, next: Option<PhaseOfPlay> }
        enum PhaseOfPlay { Copy(Box<Preparation>), Many { jobs: SharedVec<CustomMechanic> } }
        struct Preparation { external: legality_work::Rows<u64> }
        struct CustomMechanic { previous: Box<[Option<SharedVec<CardId>>; 2]> }
        fn target_clause(){ membership.contains(linear::identity(Some(card))) }
        fn gather(){ let mut rows=Vec::new(); for id in ids{rows.push(id);} rows.iter().any(|id|*id==key) }
        fn colors(){ mana[..5].iter().any(|n|*n!=0) }
        fn total(){ legality_work::rows(&selected[..index]).contains(&id) }
    "#);
    safe.parse(
        "engine_inherited_activations.rs",
        r#"
        struct LayerSixObject { inherited: legality_work::Rows<Descriptor> }
        struct DonorInventory { borrowed: legality_work::Rows<Descriptor> }
        impl DonorInventory {
            fn grant_has_activation(&self){ self.borrowed_kinds.get(key) }
            fn visit(&self){ self.borrowed.iter().any(emit) }
        }
    "#,
    );
    assert!(safe.issues().is_empty(), "{:?}", safe.issues());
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
fn new_priority_actions_need_a_direct_raw_route() {
    let mut code = Code::default();
    code.parse(
        "actions/lib.rs",
        r#"define_actions! {
        PlayLand { card: CardId }, AnnounceBlitzWithOrigin { object: ObjectRef },
        BeginConvoke, PlayResolutionLandBack { object: ObjectRef },
    }"#,
    );
    code.parse(
        "engine.rs",
        r#"impl Game {
        fn priority_card(a: Action) -> Option<CardId> {
            match a { Action::PlayLand { card } => Some(card), _ => None }
        }
    }"#,
    );
    assert_eq!(
        code.issues(),
        BTreeSet::from([
            "Game::priority_card must handle AnnounceBlitzWithOrigin for raw validation".into()
        ])
    );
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
