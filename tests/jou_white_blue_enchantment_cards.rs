//! Constellation, enchantment interactions, and white and blue zone changes.
use super::jou_white_blue_attachment_cards::{SIREN, bestow};
use super::jou_white_blue_cards::{activate, activation, attackers, end_turn, fork, pair, target};
use crate::support::*;
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

fn step(g: &mut Game, step: Step) {
    g.begin_step(step);
    g.prepare_triggers();
}

#[test]
fn skybind_can_exile_a_land_or_borrowed_creature_and_returns_only_the_original_exile() {
    let mut g = scenario(P);
    let sky = put(&mut g, P, "Skybind", Zone::Hand);
    let land = put(&mut g, P, "Island", Zone::Battlefield);
    let borrowed = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.change_controller(g.object_ref(borrowed), P);
    let enchanted = put(&mut g, Q, "Nyx-Fleece Ram", Zone::Battlefield);
    cast(&mut g, sky, None);
    pair(&mut g);
    reject(&mut g, Action::FinishTargets);
    reject(&mut g, target(sky));
    reject(&mut g, target(enchanted));
    act(&mut g, target(borrowed));
    let mut invalid = g.clone();
    let scare = put(&mut invalid, P, "Jump Scare", Zone::Hand);
    cast(&mut invalid, scare, Some(Target::Card(borrowed)));
    settle(&mut invalid);
    assert!(invalid.on_battlefield(borrowed));
    settle(&mut g);
    assert_eq!(g.object_view(borrowed).zone, Zone::Exile);

    let mut stale = g.clone();
    stale.move_object(borrowed, Zone::Hand);
    stale.move_object(borrowed, Zone::Exile);
    step(&mut stale, Step::End);
    settle(&mut stale);
    assert_eq!(stale.object_view(borrowed).zone, Zone::Exile);
    step(&mut g, Step::End);
    settle(&mut g);
    assert!(g.on_battlefield(borrowed));
    assert_eq!(g.object_view(borrowed).controller, Q);

    let flash = put(&mut g, P, "Dictate of Heliod", Zone::Hand);
    cast(&mut g, flash, None);
    pair(&mut g);
    act(&mut g, target(land));
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Exile);
    g.move_object(sky, Zone::Graveyard);
    pair(&mut g);
    assert_eq!(g.state.active, Q);
    assert_eq!(g.object_view(land).zone, Zone::Exile);
    settle(&mut g);
    step(&mut g, Step::End);
    settle(&mut g);
    assert!(g.on_battlefield(land));
}

#[test]
fn naiads_protect_a_creature_from_blocks_on_entry_and_another_enchantment_until_cleanup() {
    let mut g = scenario(P);
    let naiads = put(&mut g, P, "Whitewater Naiads", Zone::Hand);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    cast(&mut g, naiads, None);
    pair(&mut g);
    assert_eq!(stats(&g, naiads), (4, 4));
    reject(&mut g, Action::FinishTargets);
    assert!(g.legal_actions().contains(&target(naiads)));
    act(&mut g, target(ally));
    settle(&mut g);
    assert!(!g.can_block_pair(blocker, ally));
    assert!(g.can_block_pair(blocker, other));
    let aura = put(&mut g, P, "Thassa's Ire", Zone::Hand);
    cast(&mut g, aura, None);
    pair(&mut g);
    act(&mut g, target(enemy));
    settle(&mut g);
    assert!(g.keywords(enemy).contains(Keywords::CANT_BE_BLOCKED));
    let mut combat = g.clone();
    attackers(&mut combat);
    for card in [ally, other] {
        act(&mut combat, Action::Attack { card });
    }
    act(&mut combat, Action::FinishAttackers);
    pair(&mut combat);
    reject(
        &mut combat,
        Action::Block {
            blocker,
            attacker: ally,
        },
    );
    act(
        &mut combat,
        Action::Block {
            blocker,
            attacker: other,
        },
    );
    act(&mut combat, Action::FinishBlockers);
    let flash = put(&mut combat, P, "Dictate of Heliod", Zone::Hand);
    combat.state.players[P.index()].mana = [6; 6];
    cast(&mut combat, flash, None);
    pair(&mut combat);
    act(&mut combat, target(other));
    settle(&mut combat);
    assert!(combat.keywords(other).contains(Keywords::CANT_BE_BLOCKED));
    pair(&mut combat);
    // The already-blocked Giant stays blocked. Only the 4/4 Bear connects.
    assert_eq!(combat.state.players[Q.index()].life, 16);

    end_turn(&mut g);
    assert!(!g.keywords(ally).contains(Keywords::CANT_BE_BLOCKED));
    assert!(g.can_block_pair(ally, enemy));
    let opposing = put(&mut g, Q, "Dictate of Heliod", Zone::Hand);
    g.state.players[Q.index()].mana = [6; 6];
    cast(&mut g, opposing, None);
    settle(&mut g);
    assert!(g.can_block_pair(ally, enemy));
}

#[test]
fn siren_gains_control_in_time_for_the_stolen_naiads_constellation() {
    let mut g = scenario(P);
    let naiads = put(&mut g, Q, "Whitewater Naiads", Zone::Battlefield);
    let sword = put(&mut g, Q, "Short Sword", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(sword), g.object_ref(naiads)));
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let siren = put(&mut g, P, "Hypnotic Siren", Zone::Hand);
    bestow(&mut g, siren, naiads, SIREN);
    pair(&mut g);
    assert_eq!(g.object_view(naiads).controller, P);
    assert_eq!(stats(&g, naiads), (6, 6));
    assert!(g.keywords(naiads).contains(Keywords::FLYING));
    assert_eq!(g.object_view(sword).controller, Q);
    assert_eq!(g.actor(), Some(P));
    act(&mut g, target(ally));
    assert_eq!(g.state.stack[0].controller, P);
    settle(&mut g);
    assert!(!g.can_block_pair(naiads, ally));
    g.move_object(siren, Zone::Graveyard);
    g.state_based_actions();
    assert_eq!(g.object_view(naiads).controller, Q);
    assert_eq!(stats(&g, naiads), (5, 5));
    assert!(!g.keywords(naiads).contains(Keywords::FLYING));
    assert!(!g.can_block_pair(naiads, ally));
}

#[test]
fn rise_creates_two_blue_flying_enchantment_birds_before_scry_and_two_constellation_triggers() {
    let mut g = scenario(P);
    let observer = put(&mut g, P, "Setessan Champion", Zone::Battlefield);
    let top = put(&mut g, P, "Island", Zone::Library);
    let spell = put(&mut g, P, "Rise of Eagles", Zone::Hand);
    cast(&mut g, spell, None);
    pair(&mut g);
    let birds: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(birds.len(), 2);
    for bird in birds {
        let view = g.object_view(bird);
        assert_eq!(view.kinds, CREATURE_KIND | ENCHANTMENT_KIND);
        assert!(view.has_subtype("Bird"));
        assert_eq!(view.colors, 2);
        assert!(g.keywords(bird).contains(Keywords::FLYING));
        assert_eq!(stats(&g, bird), (2, 2));
    }
    assert_eq!(g.counter_count(observer, CounterKind::PlusOne), 0);
    assert!(g.observe(Q).library_choice.is_none());
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].library[0], top);
    assert_eq!(g.counter_count(observer, CounterKind::PlusOne), 2);
    assert_eq!(g.hand_count(P), 2);
}

#[test]
fn chimera_requires_a_controlled_enchantment_at_our_upkeep_including_itself() {
    let mut g = scenario(Q);
    let chimera = put(&mut g, P, "Riptide Chimera", Zone::Battlefield);
    assert_eq!(stats(&g, chimera), (3, 4));
    assert!(g.keywords(chimera).contains(Keywords::FLYING));
    let ordinary = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let opposing = put(&mut g, Q, "Glorious Anthem", Zone::Battlefield);
    let borrowed = put(&mut g, Q, "Thassa's Ire", Zone::Battlefield);
    g.change_controller(g.object_ref(borrowed), P);
    step(&mut g, Step::Upkeep);
    assert!(g.state.stack.is_empty());
    g.state.active = P;
    step(&mut g, Step::Upkeep);
    assert!(g.state.stack[0].targets.is_empty());
    pair(&mut g);
    reject(&mut g, Action::FinishEffectChoice);
    for id in [ordinary, opposing] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseEffectObject { object });
    }
    for (id, owner) in [(chimera, P), (borrowed, Q)] {
        let mut branch = g.clone();
        let object = branch.object_ref(id);
        fork(&mut branch, Action::ChooseEffectObject { object });
        settle(&mut branch);
        assert_eq!(branch.object_view(id).zone, Zone::Hand);
        assert_eq!(branch.object_view(id).owner, owner);
        assert_eq!(branch.hand_count(owner), 1);
    }
}

#[test]
fn scourge_counts_current_islands_and_returns_only_opposing_creatures_at_the_live_threshold() {
    let mut g = scenario(P);
    put(&mut g, P, "Island", Zone::Battlefield);
    put(&mut g, Q, "Island", Zone::Battlefield);
    let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let stolen = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    g.change_controller(g.object_ref(stolen), Q);
    let equal = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.state.objects[equal as usize].gained_keywords = Keywords::HEXPROOF;
    let high = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let scourge = put(&mut g, P, "Scourge of Fleets", Zone::Hand);
    cast(&mut g, scourge, None);
    pair(&mut g);
    assert_eq!(stats(&g, scourge), (6, 6));
    assert!(g.state.stack[0].targets.is_empty());
    let mut fewer = g.clone();
    settle(&mut fewer);
    assert!(fewer.on_battlefield(stolen) && fewer.on_battlefield(equal));
    put(&mut g, P, "Breeding Pool", Zone::Battlefield);
    let mut larger = g.clone();
    let growth = put(&mut larger, P, "Giant Growth", Zone::Hand);
    cast(&mut larger, growth, Some(Target::Card(stolen)));
    settle(&mut larger);
    assert!(larger.on_battlefield(stolen));
    settle(&mut g);
    for id in [own, high, scourge] {
        assert!(g.on_battlefield(id));
    }
    for id in [stolen, equal] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
    assert_eq!(g.hand_count(P), 1);
    assert_eq!(g.hand_count(Q), 1);
}

#[test]
fn pull_can_take_neither_either_or_both_spell_types_and_only_exiles_itself_if_it_resolves() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Pull from the Deep", Zone::Hand);
    let instant = put(&mut g, P, "Shock", Zone::Graveyard);
    let sorcery = put(&mut g, P, "Divination", Zone::Graveyard);
    let opponent = put(&mut g, Q, "Shock", Zone::Graveyard);
    let extra = put(&mut g, P, "Naturalize", Zone::Graveyard);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(opponent));
    reject(&mut g, target(sorcery));
    for take_instant in [true, false] {
        for take_sorcery in [true, false] {
            let mut branch = g.clone();
            act(
                &mut branch,
                if take_instant {
                    target(instant)
                } else {
                    Action::FinishTargets
                },
            );
            reject(&mut branch, target(extra));
            act(
                &mut branch,
                if take_sorcery {
                    target(sorcery)
                } else {
                    Action::FinishTargets
                },
            );
            pay(&mut branch);
            if take_instant {
                let mut missing = branch.clone();
                missing.move_object(instant, Zone::Exile);
                missing.move_object(instant, Zone::Graveyard);
                settle(&mut missing);
                assert_eq!(missing.object_view(instant).zone, Zone::Graveyard);
                assert_eq!(
                    missing.object_view(sorcery).zone,
                    if take_sorcery {
                        Zone::Hand
                    } else {
                        Zone::Graveyard
                    }
                );
                assert_eq!(
                    missing.object_view(spell).zone,
                    if take_sorcery {
                        Zone::Exile
                    } else {
                        Zone::Graveyard
                    }
                );
            }
            settle(&mut branch);
            assert_eq!(branch.object_view(spell).zone, Zone::Exile);
            for (card, taken) in [
                (instant, take_instant),
                (sorcery, take_sorcery),
                (opponent, false),
                (extra, false),
            ] {
                assert_eq!(
                    branch.object_view(card).zone,
                    if taken { Zone::Hand } else { Zone::Graveyard }
                );
            }
        }
    }
}

#[test]
fn dakra_publicly_reveals_both_tops_before_one_choice_between_graveyards_and_draws() {
    let mut g = scenario(Q);
    let mystic = put(&mut g, P, "Dakra Mystic", Zone::Battlefield);
    assert_eq!(stats(&g, mystic), (1, 1));
    let mine = put(&mut g, P, "Island", Zone::Library);
    let theirs = put(&mut g, Q, "Mountain", Zone::Library);
    act(&mut g, Action::Pass);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, activation(mystic));
    g.state.players[P.index()].mana = [0, 1, 0, 0, 0, 0];
    activate(&mut g, mystic, None);
    assert!(g.object_view(mystic).tapped);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    g.state.players[P.index()].mana[1] = 1;
    reject(&mut g, activation(mystic));
    assert!(g.observe(P).zone_reveals.is_empty());
    pair(&mut g);
    assert_eq!(g.actor(), Some(P));
    for who in [P, Q] {
        let view = g.observe(who);
        assert_eq!(
            view.known_library_top[P.index()].unwrap().card,
            Card::Island
        );
        assert_eq!(
            view.known_library_top[Q.index()].unwrap().card,
            Card::Mountain
        );
        assert_eq!(
            view.zone_reveals
                .iter()
                .map(|r| r.owner)
                .collect::<Vec<_>>(),
            [Q, P]
        );
    }
    for accept in [true, false] {
        let mut branch = g.clone();
        fork(&mut branch, Action::ChooseOptional { accept });
        settle(&mut branch);
        for (id, owner) in [(mine, P), (theirs, Q)] {
            assert_eq!(
                branch.object_view(id).zone,
                if accept { Zone::Graveyard } else { Zone::Hand }
            );
            assert_eq!(
                branch.state.players[owner.index()].cards_drawn_this_turn,
                u64::from(!accept)
            );
            if !accept {
                assert!(
                    branch
                        .observe(owner.other())
                        .known_hand
                        .contains(&branch.object_ref(id))
                );
            }
        }
    }
}

#[test]
fn deicide_exiles_the_enchantment_then_uses_the_exiled_card_and_former_controllers_zones() {
    let mut g = scenario(P);
    let god = "Heliod, Sun-Crowned";
    let stolen = put(&mut g, P, god, Zone::Battlefield);
    g.change_controller(g.object_ref(stolen), Q);
    assert!(!g.has_subtype(stolen, "God"));
    let ordinary = put(&mut g, Q, "Thassa's Ire", Zone::Battlefield);
    let creature = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let mine = put(&mut g, P, god, Zone::Hand);
    let other = put(&mut g, Q, "Thassa's Ire", Zone::Hand);
    let grave = put(&mut g, Q, god, Zone::Graveyard);
    let left = put(&mut g, Q, god, Zone::Graveyard);
    let hand = put(&mut g, Q, god, Zone::Hand);
    let library = put(&mut g, Q, god, Zone::Library);
    let spell = put(&mut g, P, "Deicide", Zone::Hand);
    let seed = g.state.rng.0;
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(creature));
    let mut plain = g.clone();
    act(&mut plain, target(ordinary));
    pay(&mut plain);
    settle(&mut plain);
    assert_eq!(plain.object_view(ordinary).zone, Zone::Exile);
    assert_eq!(plain.object_view(other).zone, Zone::Hand);
    assert_eq!(plain.state.rng.0, seed);
    act(&mut g, target(stolen));
    pay(&mut g);
    pair(&mut g);
    assert_eq!(g.object_view(stolen).zone, Zone::Exile);
    assert!(g.has_subtype(stolen, "God"));
    assert_eq!(g.actor(), Some(P));
    assert!(g.observe(P).effect_choice.is_some());
    assert!(g.observe(Q).effect_choice.is_none());
    for id in [mine, other] {
        let object = g.object_ref(id);
        reject(&mut g, Action::SelectResolutionExile { object });
    }
    let mut none = g.clone();
    fork(&mut none, Action::FinishSearch);
    assert_ne!(none.state.rng.0, seed);
    assert_eq!(none.object_view(library).zone, Zone::Library);
    assert_eq!(none.object_view(hand).zone, Zone::Hand);
    assert_eq!(none.object_view(grave).zone, Zone::Graveyard);
    for id in [hand, library, grave] {
        let object = g.object_ref(id);
        fork(&mut g, Action::SelectResolutionExile { object });
        assert!(g.observe(Q).effect_choice.is_none());
    }
    fork(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert_ne!(g.state.rng.0, seed);
    for id in [hand, library, grave] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(g.object_view(left).zone, Zone::Graveyard);
    assert_eq!(g.object_view(mine).zone, Zone::Hand);
    assert_eq!(g.object_view(other).zone, Zone::Hand);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn constellation_matches_the_source_even_when_it_enters_without_the_enchantment_type() {
    use rustmage_core::cards::authored::CardRules;
    // Isolate the printed source clause from the type filter on other entrants.
    // Give an ordinary creature the actual triggered ability, without changing its types.
    static CASES: std::sync::LazyLock<[CardRules; 2]> = std::sync::LazyLock::new(|| {
        ["Skybind", "Whitewater Naiads"].map(|name| CardRules {
            effect: Effect::Creature(2, 2),
            triggers: Card::from_name(name).unwrap().triggers(),
            ..CardRules::EMPTY
        })
    });
    for (i, rules) in CASES.iter().enumerate() {
        let _guard = fixture_rules::activate(&[(Card::GrizzlyBears, rules)]);
        let mut g = scenario(P);
        let bearer = put(&mut g, P, "Grizzly Bears", Zone::Hand);
        let recipient = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        cast(&mut g, bearer, None);
        pair(&mut g);
        assert!(
            g.legal_actions().contains(&target(recipient)),
            "case {i} missed its own entry"
        );
        act(&mut g, target(recipient));
        settle(&mut g);
        if i == 0 {
            assert_eq!(g.object_view(recipient).zone, Zone::Exile);
        } else {
            assert!(g.keywords(recipient).contains(Keywords::CANT_BE_BLOCKED));
        }
        let other = put(&mut g, P, "Bear Cub", Zone::Hand);
        cast(&mut g, other, None);
        settle(&mut g);
        assert!(g.on_battlefield(other));
    }
}
