//! A revealed hand batch followed by private, separately limited name searches.
use crate::{
    forks::{aim, branch},
    passes,
    support::*,
};
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules, one},
        *,
    },
    engine::*,
    rng::Rng,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::RevealTargetHandExileNonlandsAndSearch(
            AmountValue::ChosenX,
        )],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn rules() -> fixture_rules::Guard {
    fixture_rules::activate(&[(Card::from_name("Damnable Pact").unwrap(), &SPELL)])
}

fn announce(g: &mut Game, x: u32) {
    let card = put(g, P, "Damnable Pact", Zone::Hand);
    act(g, Action::AnnounceCast { card });
    act(g, Action::ChooseX { value: x });
    reject(
        g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    aim(g, Target::Player(Q));
    pay(g);
}

fn pick(object: ObjectRef) -> Action {
    Action::SelectResolutionExile { object }
}
fn select(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    branch(g, pick(object));
}
fn denied(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    reject(g, pick(object));
}
fn search(g: &Game, name: &str) -> EffectChoiceView {
    assert_eq!(g.state.pending, Pending::EffectChoice { player: P });
    assert!(g.observe(Q).effect_choice.is_none());
    let view = g.observe(P).effect_choice.unwrap();
    assert!(view.optional);
    assert!(
        matches!(view.kind,EffectChoiceKind::NamedSearch {owner:Q,name:chosen,..} if chosen.as_str()==name)
    );
    view
}

fn shuffled(g: &Game, mut before: Rng, mut cards: Vec<CardId>) {
    before.shuffle(&mut cards);
    assert_eq!(g.state.rng, before);
    assert_eq!(&g.state.players[1].library[..], cards.as_slice());
    assert!(g.state.resolving.is_none());
    assert_eq!(g.state.pending, Pending::Priority);
    for viewer in [P, Q] {
        let view = g.observe(viewer);
        assert!(view.effect_choice.is_none());
        assert!(view.known_library_top[1].is_none());
    }
}

#[test]
fn hand_exile_is_one_batch_and_each_name_search_has_its_own_private_selection() {
    let _rules = rules();
    let mut g = scenario(P);
    let first = put(&mut g, Q, "Shock", Zone::Hand);
    let second = put(&mut g, Q, "Divination", Zone::Hand);
    let land = put(&mut g, Q, "Island", Zone::Hand);
    let hand = put(&mut g, Q, "Shock", Zone::Hand);
    let grave = put(&mut g, Q, "Shock", Zone::Graveyard);
    let left = put(&mut g, Q, "Shock", Zone::Library);
    let taken = put(&mut g, Q, "Shock", Zone::Library);
    let other = put(&mut g, Q, "Divination", Zone::Library);
    let hidden = put(&mut g, Q, "Grizzly Bears", Zone::Library);
    let foreign = put(&mut g, P, "Shock", Zone::Graveyard);
    let ours = g.state.players[0].library.clone();
    let library = g.state.players[1].library.to_vec();
    let before = g.state.rng;
    announce(&mut g, 2);
    assert!(!g.observe(P).objects.iter().any(|row| row.id == first));
    passes(&mut g);
    let viewer = g.observe(P);
    for id in [first, second, land, hand] {
        assert!(viewer.known_hand.contains(&g.object_ref(id)));
    }
    let prompt = viewer.effect_choice.unwrap();
    assert_eq!(
        prompt.kind,
        EffectChoiceKind::ExileRevealedNonlands { owner: Q }
    );
    assert_eq!(prompt.amount, 2);
    assert!(prompt.inspected_cards.is_none());
    assert_eq!(
        prompt.candidates,
        [first, second, hand].map(|id| g.object_ref(id))
    );
    assert!(g.observe(Q).effect_choice.is_none());
    for id in [land, grave, left, foreign] {
        denied(&mut g, id);
    }
    reject(&mut g, Action::FinishSearch);
    reject(&mut g, Action::Pass);
    let original = g.object_ref(first);
    select(&mut g, first);
    assert_eq!(g.object_ref(first), original);
    assert_eq!(g.object_view(first).zone, Zone::Hand);
    denied(&mut g, first);
    let mut early = g.clone();
    branch(&mut early, Action::FinishEffectChoice);
    search(&early, "Shock");
    branch(&mut early, Action::FinishSearch);
    shuffled(&early, before, library.clone());
    assert_eq!(early.object_view(second).zone, Zone::Hand);
    select(&mut g, second);
    for id in [first, second] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    reject(&mut g, pick(original));
    reject(&mut g, Action::FinishEffectChoice);
    reject(&mut g, Action::AnnounceCast { card: hand });
    let prompt = search(&g, "Shock");
    assert_eq!(
        prompt.candidates,
        [hand, grave, left, taken].map(|id| g.object_ref(id))
    );
    let inspected = prompt.inspected_cards.unwrap();
    assert!(
        inspected
            .iter()
            .any(|row| row.id == hidden && row.zone == Zone::Library)
    );
    assert!(
        inspected
            .iter()
            .any(|row| row.id == land && row.zone == Zone::Hand)
    );
    assert!(!g.observe(Q).objects.iter().any(|row| row.id == hidden));
    for id in [first, land, other, foreign, hidden] {
        denied(&mut g, id);
    }
    let mut alternate = g.clone();
    select(&mut alternate, left);
    select(&mut g, taken);
    assert_eq!(
        serde_json::to_value(g.observe(Q)).unwrap(),
        serde_json::to_value(alternate.observe(Q)).unwrap()
    );
    denied(&mut g, taken);
    select(&mut g, grave);
    select(&mut g, hand);
    assert_eq!(g.object_view(hand).zone, Zone::Hand);
    assert_eq!(g.object_view(taken).zone, Zone::Library);
    branch(&mut g, Action::FinishSearch);
    for id in [taken, grave, hand] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(g.state.rng, before);
    let prompt = search(&g, "Divination");
    assert!(prompt.selected[0].is_empty());
    assert_eq!(prompt.candidates, [g.object_ref(other)]);
    denied(&mut g, left);
    select(&mut g, other);
    branch(&mut g, Action::FinishSearch);
    shuffled(
        &g,
        before,
        library
            .into_iter()
            .filter(|id| ![taken, other].contains(id))
            .collect(),
    );
    assert_eq!(g.object_view(land).zone, Zone::Hand);
    assert!(g.observe(P).known_hand.contains(&g.object_ref(land)));
    assert_eq!(g.object_view(other).zone, Zone::Exile);
    assert_eq!(g.object_view(left).zone, Zone::Library);
    assert_eq!(g.state.players[0].library, ours);
}

#[test]
fn zero_decline_empty_and_prevented_batches_shuffle_without_any_search() {
    let _rules = rules();
    for (x, nonland, prevented) in [
        (0, true, false),
        (1, false, false),
        (2, true, false),
        (1, true, true),
    ] {
        let mut g = scenario(P);
        let name = if nonland { "Shock" } else { "Forest" };
        let in_hand = put(&mut g, Q, name, Zone::Hand);
        let top = put(&mut g, Q, "Shock", Zone::Library);
        let hand = g.object_ref(in_hand);
        let top = g.object_ref(top);
        g.remember_private_library_top(Q, P, top);
        let before = g.state.rng;
        let library = g.state.players[1].library.to_vec();
        announce(&mut g, x);
        passes(&mut g);
        assert!(g.observe(P).known_hand.contains(&hand));
        if nonland && x > 0 {
            assert!(g.observe(P).known_library_top[1].is_some());
            if prevented {
                with_prevented_zone_move(hand, || branch(&mut g, pick(hand)));
            } else {
                branch(&mut g, Action::FinishEffectChoice);
            }
        }
        shuffled(&g, before, library);
        assert_eq!(g.object_ref(in_hand), hand);
    }
    let mut empty = scenario(P);
    announce(&mut empty, 2);
    let before = empty.state.rng;
    let library = empty.state.players[1].library.to_vec();
    passes(&mut empty);
    shuffled(&empty, before, library);
}

#[test]
fn illegal_target_skips_revelation_and_shuffle() {
    let _rules = rules();
    let mut g = scenario(P);
    let id = put(&mut g, Q, "Shock", Zone::Hand);
    announce(&mut g, 2);
    put(&mut g, Q, "Leyline of Sanctity", Zone::Battlefield);
    let before = g.state.rng;
    let library = g.state.players[1].library.clone();
    passes(&mut g);
    assert_eq!(g.state.rng, before);
    assert_eq!(g.state.players[1].library, library);
    assert!(g.state.resolving.is_none());
    assert!(!g.observe(P).known_hand.contains(&g.object_ref(id)));
    assert_eq!(g.object_view(id).zone, Zone::Hand);
}

#[test]
fn repeated_names_recapture_a_restricted_window_and_offer_previously_omitted_matches() {
    let _rules = rules();
    let mut g = scenario(P);
    put(&mut g, Q, "Aven Mindcensor", Zone::Battlefield);
    let [first, second, kept] = [(); 3].map(|_| put(&mut g, Q, "Shock", Zone::Hand));
    let outside = put(&mut g, Q, "Shock", Zone::Library);
    for _ in 0..3 {
        put(&mut g, Q, "Mountain", Zone::Library);
    }
    let top = put(&mut g, Q, "Shock", Zone::Library);
    let before = g.state.rng;
    let mut library = g.state.players[1].library.to_vec();
    announce(&mut g, 2);
    passes(&mut g);
    select(&mut g, first);
    select(&mut g, second);
    let first = search(&g, "Shock");
    assert!(
        !first
            .inspected_cards
            .unwrap()
            .iter()
            .any(|row| row.id == outside)
    );
    assert_eq!(first.candidates, [g.object_ref(kept), g.object_ref(top)]);
    denied(&mut g, outside);
    select(&mut g, top);
    branch(&mut g, Action::FinishSearch);
    assert_eq!(g.state.rng, before);
    let next = search(&g, "Shock");
    assert!(
        next.inspected_cards
            .unwrap()
            .iter()
            .any(|row| row.id == outside)
    );
    assert_eq!(next.candidates, [g.object_ref(kept), g.object_ref(outside)]);
    select(&mut g, kept);
    select(&mut g, outside);
    branch(&mut g, Action::FinishSearch);
    library.retain(|id| ![top, outside].contains(id));
    shuffled(&g, before, library);
    assert_eq!(g.object_view(kept).zone, Zone::Exile);
}

#[test]
fn split_names_search_both_halves_but_only_offer_the_physical_card_once() {
    let _rules = rules();
    let mut g = scenario(P);
    let split = Card::from_name("Thrash // Threat").unwrap();
    let first = spawn(&mut g, Q, split, Zone::Hand);
    let [left, right] = split
        .split_faces()
        .unwrap()
        .map(|face| spawn(&mut g, Q, face, Zone::Graveyard));
    let same = spawn(&mut g, Q, split, Zone::Library);
    let wrong = put(&mut g, Q, "Fire // Ice", Zone::Graveyard);
    announce(&mut g, 1);
    passes(&mut g);
    select(&mut g, first);
    let view = search(&g, "Thrash");
    assert!(
        matches!(view.kind,EffectChoiceKind::NamedSearch{other_name:Some(name),..} if name.as_str()=="Threat")
    );
    assert_eq!(
        view.candidates,
        [left, right, same].map(|id| g.object_ref(id))
    );
    denied(&mut g, wrong);
    for id in [left, right, same] {
        select(&mut g, id);
    }
    branch(&mut g, Action::FinishSearch);
    for id in [left, right, same] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
}

#[test]
fn only_successful_hand_exiles_search_and_no_choice_follows_a_departed_incarnation() {
    let _rules = rules();
    let mut g = scenario(P);
    let first = put(&mut g, Q, "Shock", Zone::Hand);
    let blocked = put(&mut g, Q, "Divination", Zone::Hand);
    let other = put(&mut g, Q, "Divination", Zone::Graveyard);
    let hit = put(&mut g, Q, "Shock", Zone::Graveyard);
    announce(&mut g, 2);
    passes(&mut g);
    select(&mut g, first);
    let stale = g.object_ref(first);
    let mut changed = g.clone();
    changed.move_object(first, Zone::Exile);
    changed.move_object(first, Zone::Hand);
    reject(&mut changed, pick(stale));
    denied(&mut changed, first);
    branch(&mut changed, Action::FinishEffectChoice);
    assert!(changed.state.resolving.is_none());
    assert_eq!(changed.object_view(first).zone, Zone::Hand);

    let blocked_ref = g.object_ref(blocked);
    with_prevented_zone_move(blocked_ref, || branch(&mut g, pick(blocked_ref)));
    assert_eq!(g.object_ref(blocked), blocked_ref);
    assert_eq!(search(&g, "Shock").candidates, [g.object_ref(hit)]);
    denied(&mut g, other);
    let old = g.object_ref(hit);
    for selected in [false, true] {
        let mut world = g.clone();
        if selected {
            select(&mut world, hit);
        }
        world.move_object(hit, Zone::Exile);
        world.move_object(hit, Zone::Graveyard);
        reject(&mut world, pick(old));
        denied(&mut world, hit);
        reject(
            &mut world,
            pick(ObjectRef {
                card: CardId::MAX,
                generation: 0,
            }),
        );
        branch(&mut world, Action::FinishSearch);
        assert!(world.state.resolving.is_none());
        assert_eq!(world.object_view(hit).zone, Zone::Graveyard);
        assert_eq!(world.object_view(other).zone, Zone::Graveyard);
    }
}

#[test]
fn indexed_search_meters_sparse_and_dense_menus_and_direct_membership() {
    let _rules = rules();
    for width in [40, 171] {
        for dense in [false, true] {
            let mut g = scenario(P);
            let first = put(&mut g, Q, "Shock", Zone::Hand);
            let mut matches = Vec::new();
            for i in 0..width {
                let eligible = dense || i == width - 1;
                let name = if eligible { "Shock" } else { "Island" };
                let id = put(&mut g, Q, name, Zone::Library);
                if eligible {
                    matches.push(g.object_ref(id));
                }
            }
            announce(&mut g, 1);
            passes(&mut g);
            select(&mut g, first);
            let last = pick(*matches.last().unwrap());
            // One menu row per distinct matching physical card. A direct check
            // must not scan all earlier candidates or nonmatching library rows.
            Game::limit_next_legality_check(64 + 8 * matches.len());
            let menu = g.legal_action_space();
            assert!(!menu.manual_actions);
            assert_eq!(
                menu.choices,
                std::iter::once(Action::Concede)
                    .chain([Action::FinishSearch])
                    .chain(matches.iter().copied().map(pick))
                    .collect::<Vec<_>>()
            );
            Game::limit_next_legality_check(48);
            assert_eq!(
                g.check_work(|| g.visit_requested_actions(Some(&last), |a| a == last)),
                Some(true)
            );
            if dense {
                check_partial_menu(&g, &pick(matches[0]));
            }
            branch(&mut g, last.clone());
            Game::limit_next_legality_check(48);
            assert_eq!(
                g.check_work(|| g.visit_requested_actions(Some(&last), |a| a == last)),
                Some(false)
            );
            reject(&mut g, last);
            branch(&mut g, Action::FinishSearch);
        }
    }
}

#[test]
fn each_search_uses_the_arrivals_of_prior_zone_replacements() {
    struct Restore;
    impl Drop for Restore {
        fn drop(&mut self) {
            zone_replacements::TEST_REDIRECT_EXILE_TO_LIBRARY_BOTTOM.set(None);
        }
    }
    let _rules = rules();
    let mut g = scenario(P);
    let [first, second] = [(); 2].map(|_| put(&mut g, Q, "Shock", Zone::Hand));
    let grave = put(&mut g, Q, "Shock", Zone::Graveyard);
    announce(&mut g, 2);
    passes(&mut g);
    select(&mut g, first);
    select(&mut g, second);
    let original = g.object_ref(grave);
    select(&mut g, grave);
    {
        let _restore = Restore;
        zone_replacements::TEST_REDIRECT_EXILE_TO_LIBRARY_BOTTOM.set(Some(original));
        branch(&mut g, Action::FinishSearch);
    }
    let after = g.object_ref(grave);
    assert_ne!(after, original);
    assert_eq!(g.object_view(grave).zone, Zone::Library);
    assert_eq!(search(&g, "Shock").candidates, [after]);
    reject(&mut g, pick(original));
    branch(&mut g, pick(after));
    branch(&mut g, Action::FinishSearch);
    assert_eq!(g.object_view(grave).zone, Zone::Exile);
}
