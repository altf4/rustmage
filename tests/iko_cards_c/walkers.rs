use super::*;

fn walker(p: Player, name: &str, loyalty: u64) -> (Game, CardId) {
    let mut g = scenario(p);
    let source = put(&mut g, p, name, Zone::Hand);
    cast(&mut g, source, None);
    settle(&mut g);
    assert_eq!(g.counter_count(source, CounterKind::Loyalty), loyalty);
    (g, source)
}

const VIVIEN: &str = "Vivien, Monsters' Advocate";
const NARSET: &str = "Narset of the Ancient Way";

#[test]
fn vivien_shows_only_her_controller_the_top_and_permits_ordinary_and_mutating_creature_spells() {
    let p = Player::P0;
    let (mut g, vivien) = walker(p, VIVIEN, 3);
    let host = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, p, "Island", Zone::Library);
    let spell = put(&mut g, p, "Shock", Zone::Library);
    assert_eq!(
        g.observe(p).known_library_top[p.index()].unwrap().object,
        g.object_ref(spell)
    );
    assert!(g.observe(p.other()).known_library_top[p.index()].is_none());
    assert!(
        !g.legal_actions()
            .iter()
            .any(|a| matches!(a,Action::AnnounceLibraryTop{object,..} if object.card==spell))
    );
    let part = put(&mut g, p, "Glowstone Recluse", Zone::Library);
    let mut gone = g.clone();
    gone.move_object(vivien, Zone::Exile);
    assert!(!gone.legal_actions().iter().any(|a| matches!(a,
        Action::AnnounceMutate{card,..}if *card==part)));
    let mut ordinary = g.clone();
    choose(
        &mut ordinary,
        |a| matches!(a,Action::AnnounceLibraryTop{object,face:CastFace::Normal,..}if object.card==part),
    );
    pay(&mut ordinary);
    settle(&mut ordinary);
    assert_eq!(stats(&ordinary, part), (2, 3));
    choose(
        &mut g,
        |a| matches!(a,Action::AnnounceMutate{card,origin:PaidCastOrigin::LibraryTop{..},..}if *card==part),
    );
    aim(&mut g, Target::Card(host));
    pay(&mut g);
    resolve(&mut g);
    branch(&mut g, Action::ChooseMutationPlacement { on_top: true });
    settle(&mut g);
    assert_eq!(stats(&g, host), (4, 5));
    assert_eq!(g.top_library_card(p), Some(spell));
    g.move_object(spell, Zone::Hand);
    assert_eq!(g.top_library_card(p), Some(land));
    reject(&mut g, Action::PlayLand { card: land });
}

#[test]
fn vivien_makes_a_separate_keyword_decision_for_each_actual_beast() {
    let p = Player::P1;
    let (g, source) = walker(p, VIVIEN, 3);
    for kind in [
        CounterKind::Reach,
        CounterKind::Vigilance,
        CounterKind::Trample,
    ] {
        let mut child = g.clone();
        act(&mut child, activation(source, 0));
        pay(&mut child);
        assert_eq!(child.counter_count(source, CounterKind::Loyalty), 4);
        resolve(&mut child);
        let beasts = tokens(&child, p);
        assert_eq!(beasts.len(), 1);
        let beast = &beasts[0];
        assert_eq!(stats(&child, beast.id), (3, 3));
        assert!(beast.has_subtype("Beast"));
        assert_eq!(beast.colors, 16);
        let object = beast.reference;
        reject(
            &mut child,
            Action::ChooseEntrantCounterKind {
                object,
                counter: CounterKind::Flying,
            },
        );
        branch(
            &mut child,
            Action::ChooseEntrantCounterKind {
                object,
                counter: kind,
            },
        );
        settle(&mut child);
        assert_eq!(child.counter_count(beast.id, kind), 1);
        reject(&mut child, activation(source, 1));
    }
    let mut doubled = g.clone();
    put(&mut doubled, p, "Doubling Season", Zone::Battlefield);
    act(&mut doubled, activation(source, 0));
    pay(&mut doubled);
    resolve(&mut doubled);
    let mut chosen = vec![];
    for kind in [CounterKind::Trample, CounterKind::Reach] {
        let object = doubled
            .legal_actions()
            .into_iter()
            .find_map(|a| match a {
                Action::ChooseEntrantCounterKind { object, counter } if counter == kind => {
                    Some(object)
                }
                _ => None,
            })
            .unwrap();
        act(
            &mut doubled,
            Action::ChooseEntrantCounterKind {
                object,
                counter: kind,
            },
        );
        chosen.push((object, kind));
    }
    settle(&mut doubled);
    assert_eq!(tokens(&doubled, p).len(), 2);
    assert_ne!(chosen[0].0, chosen[1].0);
    for (object, kind) in chosen {
        assert_eq!(doubled.counter_count(object.card, kind), 2);
    }
}

#[test]
fn vivien_search_uses_cast_x_once_even_when_the_spell_is_countered_and_the_walker_left() {
    let p = Player::P1;
    let (mut g, source) = walker(p, VIVIEN, 3);
    let equal = put(&mut g, p, "Hill Giant", Zone::Library);
    let lower = put(&mut g, p, "Bear Cub", Zone::Library);
    let zero = put(&mut g, p, "Marketback Walker", Zone::Library);
    let first = put(&mut g, p, "Marketback Walker", Zone::Hand);
    act(&mut g, activation(source, 1));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(source, CounterKind::Loyalty), 1);
    g.move_object(source, Zone::Exile);
    let other = put(&mut g, p.other(), "Spectral Sailor", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, other, None);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    let mut expired = g.clone();
    expired.finish_cleanup();
    expired.state.active = p;
    expired.state.priority = p;
    expired.state.pending = Pending::Priority;
    expired.state.step = Step::Main1;
    expired.state.players[p.index()].mana = [2; 6];
    let plain = put(&mut expired, p, "Bear Cub", Zone::Hand);
    cast(&mut expired, plain, None);
    assert_eq!(expired.state.stack.len(), 1);
    for value in [0, 2] {
        let mut child = g.clone();
        act(&mut child, Action::AnnounceCast { card: first });
        act(&mut child, Action::ChooseX { value });
        pay(&mut child);
        assert_eq!(child.state.stack.len(), 2);
        let counter = put(&mut child, p.other(), "Counterspell", Zone::Hand);
        act(&mut child, Action::Pass);
        cast(&mut child, counter, Some(Target::Spell(first)));
        resolve(&mut child);
        assert_eq!(child.object_view(first).zone, Zone::Graveyard);
        resolve(&mut child);
        reject(&mut child, Action::ChooseSearch { card: equal });
        if value == 0 {
            for card in [zero, lower] {
                reject(&mut child, Action::ChooseSearch { card });
            }
        } else {
            assert!(
                child
                    .legal_actions()
                    .contains(&Action::ChooseSearch { card: zero })
            );
            act(&mut child, Action::ChooseSearch { card: lower });
        }
        let rng = child.state.rng;
        branch(&mut child, Action::FinishSearch);
        settle(&mut child);
        assert_ne!(child.state.rng, rng);
        assert_eq!(child.on_battlefield(lower), value != 0);
        let second = put(&mut child, p, "Bear Cub", Zone::Hand);
        cast(&mut child, second, None);
        assert_eq!(child.state.stack.len(), 1);
    }
}

#[test]
fn narset_gains_life_and_produces_exactly_one_eligible_noncreature_mana() {
    let p = Player::P0;
    let (mut g, source) = walker(p, NARSET, 4);
    g.state.players[p.index()].mana = [0; 6];
    let creature = put(&mut g, p, "Gingerbrute", Zone::Hand);
    let artifact = put(&mut g, p, "Soul-Guide Lantern", Zone::Hand);
    let ability = put(&mut g, p, "Death's Oasis", Zone::Battlefield);
    act(&mut g, activation(source, 0));
    pay(&mut g);
    assert_eq!(g.counter_count(source, CounterKind::Loyalty), 5);
    resolve(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
    for i in 0..6 {
        let mut child = g.clone();
        let mut production = [0; 6];
        production[i] = 1;
        if !matches!(i, 0 | 1 | 3) {
            reject(&mut child, Action::ChooseMana { production });
            continue;
        }
        branch(&mut child, Action::ChooseMana { production });
        settle(&mut child);
        assert_eq!(child.state.players[p.index()].mana, production);
        reject(&mut child, Action::AnnounceCast { card: creature });
        reject(&mut child, activation(ability, 0));
        reject(&mut child, activation(source, 1));
        cast(&mut child, artifact, None);
        settle(&mut child);
        assert_eq!(child.state.players[p.index()].mana, [0; 6]);
    }
}

#[test]
fn narset_draws_before_optional_discard_and_can_aim_only_after_discarding_a_nonland() {
    let p = Player::P0;
    let (mut g, source) = walker(p, NARSET, 4);
    let land = put(&mut g, p, "Scene of the Crime", Zone::Hand);
    let top = put(&mut g, p, "Hill Giant", Zone::Library);
    let target_card = put(&mut g, p.other(), "Honey Mammoth", Zone::Battlefield);
    act(&mut g, activation(source, 1));
    pay(&mut g);
    assert_eq!(g.counter_count(source, CounterKind::Loyalty), 2);
    resolve(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.hand_count(p), 2);
    act(&mut g, Action::ChooseOptional { accept: true });
    let mut no_trigger = g.clone();
    act(&mut no_trigger, Action::Discard { card: land });
    settle(&mut no_trigger);
    assert_eq!(no_trigger.object_view(land).zone, Zone::Graveyard);
    assert_eq!(no_trigger.object_view(target_card).damage, 0);
    branch(&mut g, Action::Discard { card: top });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    assert!(g.legal_actions().contains(&target(source)));
    aim(&mut g, Target::Card(target_card));
    assert_eq!(g.object_view(target_card).damage, 0);
    let mut stale = g.clone();
    stale.move_object(target_card, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.object_view(target_card).zone, Zone::Hand);
    g.move_object(source, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.object_view(target_card).damage, 4);
}

#[test]
fn narsets_emblem_remains_and_deals_damage_from_noncreature_casts_but_not_copies() {
    let p = Player::P1;
    let (mut g, source) = walker(p, NARSET, 4);
    reject(&mut g, activation(source, 2));
    g.add_counter(source, CounterKind::Loyalty, 2);
    act(&mut g, activation(source, 2));
    pay(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    settle(&mut g);
    for who in [p, p.other()] {
        assert!(
            g.observe(who)
                .objects
                .iter()
                .any(|o| o.zone == Zone::Command
                    && o.card == Card::from_catalogue_id(10090)
                    && o.controller == p)
        );
    }
    let bear = put(&mut g, p, "Bear Cub", Zone::Hand);
    cast(&mut g, bear, None);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    let double = put(&mut g, p, "Galvanic Iteration", Zone::Hand);
    cast(&mut g, double, None);
    aim(&mut g, Target::Card(bear));
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    let draw = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, draw, None);
    for _ in 0..3 {
        triggers(&mut g);
        if g.legal_actions().contains(&Action::ChooseTarget {
            target: Target::Player(p.other()),
        }) {
            aim(&mut g, Target::Player(p.other()));
        } else {
            break;
        }
    }
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    assert_eq!(g.hand_count(p), 4);
}
