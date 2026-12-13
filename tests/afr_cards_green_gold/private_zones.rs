use super::interoperability::{apply_observed, continue_decision, finish_resolution, take};
use crate::support::{cast, put, scenario, spawn};
use rustmage_core::{cards::*, engine::*};

fn activate(game: &mut Game, card: CardId, slot: u16) {
    let v = game.observe(game.actor().unwrap());
    let index = v
        .actions
        .iter()
        .position(|a| {
            matches!(a,
        Action::AnnounceActivate {card: id, ability, ..} | Action::Activate {card: id, ability, ..}
            if *id == card && *ability == slot)
        })
        .unwrap();
    apply_observed(game, &v, index);
}

#[test]
fn target_and_source_departure_branches_preserve_the_foreign_top_cards_exact_owner() {
    for p in [Player::P0, Player::P1] {
        let owner = p.other();
        let mut root = scenario(p);
        let source = spawn(
            &mut root,
            p,
            Card::from_catalogue_id(8658),
            Zone::Battlefield,
        );
        let second = put(&mut root, owner, "Island", Zone::Library);
        let first = put(&mut root, owner, "Grizzly Bears", Zone::Library);
        root.begin_step(Step::Upkeep);
        root.prepare_triggers();
        for _ in 0..8 {
            let v = root.observe(root.actor().unwrap());
            if !v.stack.is_empty() {
                break;
            }
            continue_decision(&mut root, &v);
        }
        let packet = root.observe(p).stack.last().unwrap().clone();
        assert_eq!(packet.source().unwrap().object, root.object_ref(source));
        assert!(
            packet
                .targets
                .iter()
                .any(|t| t.target == Target::Player(owner))
        );
        let mut illegal = root.clone();
        illegal.state.players[owner.index()].hexproof_until_end_turn = true;
        finish_resolution(&mut illegal);
        assert!(illegal.observe(p).known_library_top[owner.index()].is_none());
        assert!(!illegal.observe(owner).casting_prohibited);
        finish_resolution(&mut root);
        assert_eq!(
            root.observe(p).known_library_top[owner.index()]
                .unwrap()
                .object,
            root.object_ref(first)
        );
        assert!(root.observe(owner).known_library_top[owner.index()].is_none());
        assert!(root.observe(owner).casting_prohibited);
        let bounce = put(&mut root, p, "Unsummon", Zone::Hand);
        cast(&mut root, bounce, Some(Target::Card(source)));
        finish_resolution(&mut root);
        assert_eq!(root.object_view(source).zone, Zone::Hand);
        assert!(root.observe(owner).casting_prohibited);
        for _ in 0..12 {
            let v = root.observe(root.actor().unwrap());
            if v.step == Step::Main1 {
                break;
            }
            continue_decision(&mut root, &v);
        }
        root.state.players[p.index()].mana = [0, 0, 0, 2, 0, 0];
        take(&mut root, Action::AnnounceCast { card: first });
        assert!(root.observe(p).known_library_top[owner.index()].is_none());
        take(
            &mut root,
            Action::PayCosts {
                payment: [0, 0, 0, 2, 0, 0],
            },
        );
        let paid = root.observe(owner).stack.last().unwrap().cast.unwrap();
        assert!(paid.spend_any_color);
        assert_eq!(paid.origin, Zone::Library);
        assert_eq!(
            root.observe(p).known_library_top[owner.index()]
                .unwrap()
                .object,
            root.object_ref(second)
        );
        assert!(root.observe(owner).known_library_top[owner.index()].is_none());
        finish_resolution(&mut root);
        take(&mut root, Action::PlayLand { card: second });
        for card in [first, second] {
            let public = root.object_view(card);
            assert_eq!(
                (public.zone, public.owner, public.controller),
                (Zone::Battlefield, owner, p)
            );
        }
        root.finish_cleanup();
        assert!(!root.observe(owner).casting_prohibited);
        assert!(root.observe(p).known_library_top[owner.index()].is_none());
    }
}

#[test]
fn voluntary_private_card_selection_uses_the_exact_value_and_reveals_only_the_selection() {
    let p = Player::P1;
    for library_search in [false, true] {
        let mut root = scenario(p);
        let (physical, slot) = if library_search { (8610, 0) } else { (8601, 1) };
        let id = spawn(&mut root, p, Card::from_catalogue_id(physical), Zone::Hand);
        cast(&mut root, id, None);
        finish_resolution(&mut root);
        if library_search {
            root.set_counters(id, Counters::of(CounterKind::Harmony, 2));
        }
        let wrong = put(&mut root, p, "Forest", Zone::Library);
        let small = put(&mut root, p, "Llanowar Elves", Zone::Library);
        let ordinary = put(&mut root, p, "Grizzly Bears", Zone::Library);
        let legend = put(&mut root, p, "Giada, Font of Hope", Zone::Library);
        activate(&mut root, id, slot);
        for _ in 0..16 {
            let v = root.observe(root.actor().unwrap());
            if v.search_choice.is_some() || v.library_selection.is_some() {
                break;
            }
            continue_decision(&mut root, &v);
        }
        let choice = root.observe(p);
        let hidden = root.observe(p.other());
        assert!(
            hidden.search_choice.is_none()
                && hidden.library_selection.is_none()
                && hidden.actions.is_empty()
        );
        let action = |card| {
            if library_search {
                Action::ChooseSearch { card }
            } else {
                Action::SelectLibrary { card }
            }
        };
        assert!(!choice.actions.contains(&action(wrong)));
        assert_eq!(choice.actions.contains(&action(small)), !library_search);
        for selected in [None, Some(ordinary), Some(legend)] {
            let mut game = root.clone();
            if let Some(card) = selected {
                take(&mut game, action(card));
            }
            let done = if library_search {
                Action::FinishSearch
            } else {
                Action::FinishLibrarySelection
            };
            if game.observe(p).actions.contains(&done) {
                take(&mut game, done);
            }
            finish_resolution(&mut game);
            let v = game.observe(p.other());
            for id in [wrong, small, ordinary, legend] {
                let revealed = v.objects.iter().any(|o| o.id == id && o.zone == Zone::Hand);
                assert_eq!(revealed, selected == Some(id));
            }
            let found_legend = selected == Some(legend);
            assert_eq!(
                v.players[p.index()].life,
                20 + if found_legend && !library_search {
                    3
                } else {
                    0
                }
            );
            let treasures = v
                .objects
                .iter()
                .filter(|o| {
                    o.is_token()
                        && o.zone == Zone::Battlefield
                        && o.controller == p
                        && o.card == Card::from_catalogue_id(5302)
                })
                .count();
            assert_eq!(treasures, usize::from(found_legend && library_search));
        }
    }
}
