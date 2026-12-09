use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn activate(g: &mut Game, card: CardId, ability: u16) {
    act(
        g,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    pay(g);
}
fn advance_to(g: &mut Game, expected: &Action) {
    for _ in 0..20 {
        if g.legal_actions().contains(expected) {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::PutTrigger { .. } | Action::Pass | Action::FinishTargets
            )
        });
    }
    panic!("expected {expected:?}");
}
fn resolve_at(g: &mut Game, target: Target) {
    let action = Action::ChooseTarget { target };
    advance_to(g, &action);
    act(g, action);
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    settle(g);
}
#[test]
fn welding_discards_and_searches_leave_the_right_cards_in_the_right_zones() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bow = put(&mut g, p, "Short Bow", Zone::Graveyard);
    let weld = put(&mut g, p, "Emergency Weld", Zone::Hand);
    cast(&mut g, weld, Some(Target::Card(bow)));
    let mut stale = g.clone();
    stale.move_object(bow, Zone::Exile);
    settle(&mut stale);
    assert_eq!(stale.controlled_token_ids(p).count(), 0);
    settle(&mut g);
    assert_eq!(g.object_view(bow).zone, Zone::Hand);
    assert!(
        g.controlled_token_ids(p)
            .any(|id| g.object_view(id).card == Card::from_catalogue_id(6973))
    );
    let caress = put(&mut g, p, "Gix's Caress", Zone::Hand);
    let victim = put(&mut g, p.other(), "Bear Cub", Zone::Hand);
    let land = put(&mut g, p.other(), "Forest", Zone::Hand);
    cast(&mut g, caress, Some(Target::Player(p.other())));
    let hand = Action::ChooseRevealedDiscard {
        object: g.object_ref(victim),
    };
    advance_to(&mut g, &hand);
    let bad = Action::ChooseRevealedDiscard {
        object: g.object_ref(land),
    };
    reject(&mut g, bad);
    act(&mut g, hand);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    assert!(
        g.controlled_token_ids(p)
            .any(|id| g.object_view(id).card == Card::from_catalogue_id(6972)
                && g.object_view(id).tapped)
    );
    let mut g = scenario(p);
    let disciples = put(&mut g, p, "Disciples of Gix", Zone::Hand);
    let artifacts = ["Short Bow", "Goldvein Pick", "Gingerbrute"]
        .map(|name| put(&mut g, p, name, Zone::Library));
    let land = put(&mut g, p, "Island", Zone::Library);
    cast(&mut g, disciples, None);
    for artifact in artifacts {
        let select = Action::ChooseSearch { card: artifact };
        advance_to(&mut g, &select);
        reject(&mut g, Action::ChooseSearch { card: land });
        act(&mut g, select);
    }
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert!(
        artifacts
            .iter()
            .all(|&id| g.object_view(id).zone == Zone::Graveyard)
    );
}
#[test]
fn second_draw_and_death_triggers_use_the_controller_and_exclude_the_dying_card() {
    let p = Player::P1;
    for name in ["Gixian Puppeteer", "Gurgling Anointer"] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Battlefield);
        let other = put(&mut g, p, "Bear Cub", Zone::Graveyard);
        let high = put(&mut g, p, "Hill Giant", Zone::Graveyard);
        g.draw(p);
        g.draw(p);
        g.draw(p);
        g.prepare_triggers();
        settle(&mut g);
        if name == "Gixian Puppeteer" {
            assert_eq!(
                (
                    g.state.players[p.index()].life,
                    g.state.players[p.other().index()].life
                ),
                (22, 18)
            )
        } else {
            assert!(g.keywords(source).contains(Keywords::FLYING));
            assert_eq!(g.counter_count(source, CounterKind::PlusOne), 1);
        }
        g.move_object(source, Zone::Graveyard);
        g.prepare_triggers();
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(source),
            },
        );
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(high),
            },
        );
        resolve_at(&mut g, Target::Card(other));
        assert_eq!(g.object_view(other).zone, Zone::Battlefield);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    }
}

#[test]
fn skullflayer_rechecks_its_graveyard_and_vermin_uses_opposing_creature_targets_on_death() {
    let p = Player::P1;
    let mut g = scenario(p);
    let skull = put(&mut g, p, "Gixian Skullflayer", Zone::Battlefield);
    let mut gy = Vec::new();
    for _ in 0..3 {
        gy.push(put(&mut g, p, "Bear Cub", Zone::Graveyard));
    }
    g.begin_step(Step::Upkeep);
    g.give_priority();
    g.prepare_triggers();
    let mut short = g.clone();
    short.move_object(gy[0], Zone::Exile);
    settle(&mut short);
    assert_eq!(short.counter_count(skull, CounterKind::PlusOne), 0);
    settle(&mut g);
    assert_eq!(g.counter_count(skull, CounterKind::PlusOne), 1);
    let mut g = scenario(p);
    let vermin = put(&mut g, p, "Gnawing Vermin", Zone::Hand);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let before = g.state.players[p.other().index()].library.len();
    cast(&mut g, vermin, None);
    resolve_at(&mut g, Target::Player(p.other()));
    assert_eq!(g.state.players[p.other().index()].library.len(), before - 2);
    g.move_object(vermin, Zone::Graveyard);
    g.prepare_triggers();
    resolve_at(&mut g, Target::Card(enemy));
    assert_eq!(stats(&g, enemy), (2, 2));
    g.finish_cleanup();
    assert_eq!(stats(&g, enemy), (3, 3));
}

#[test]
fn graveyard_sacrifices_and_returns_change_the_named_observers_only_for_matching_events() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Gixian Infiltrator", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Island", Zone::Battlefield);
    g.sacrifice_batch(&[(p, land), (p.other(), enemy)]);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 1);
    let trench = put(&mut g, p, "Trench Stalker", Zone::Battlefield);
    let keys = Keywords::LIFELINK.union(Keywords::DEATHTOUCH);
    g.draw(p);
    assert!(!g.keywords(trench).contains(keys));
    g.draw(p);
    assert!(g.keywords(trench).contains(keys));
    put(&mut g, p, "Thran Vigil", Zone::Battlefield);
    let body = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let gear = put(&mut g, p, "Short Bow", Zone::Graveyard);
    let moves = [body, gear].map(|id| g.entry_move(id, Zone::Hand, false));
    g.stage_entries(moves.to_vec(), None);
    g.prepare_triggers();
    resolve_at(&mut g, Target::Card(trench));
    assert_eq!(g.counter_count(trench, CounterKind::PlusOne), 1);
}

#[test]
fn the_discounted_spells_require_the_right_target_or_graveyard_creatures_and_keep_the_black_cost() {
    let p = Player::P0;
    for (name, eligible) in [
        ("No One Left Behind", true),
        ("Overwhelming Remorse", false),
    ] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, name, Zone::Hand);
        let card = if eligible {
            put(&mut g, p, "Bear Cub", Zone::Graveyard)
        } else {
            for _ in 0..4 {
                put(&mut g, p, "Bear Cub", Zone::Graveyard);
            }
            put(&mut g, p.other(), "Hill Giant", Zone::Battlefield)
        };
        g.state.players[p.index()].mana = if eligible {
            [0, 0, 1, 0, 0, 1]
        } else {
            [0, 0, 1, 0, 0, 0]
        };
        let mut colorless = g.clone();
        colorless.state.players[p.index()].mana = [0, 0, 0, 0, 0, 5];
        reject(&mut colorless, Action::AnnounceCast { card: spell });
        cast(&mut g, spell, Some(Target::Card(card)));
        settle(&mut g);
        assert_eq!(
            g.object_view(card).zone,
            if eligible {
                Zone::Battlefield
            } else {
                Zone::Exile
            }
        );
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    }
}

#[test]
fn clay_revenant_returns_to_hand_while_unearth_enters_with_haste_and_exiles_on_departure() {
    let p = Player::P0;
    let mut g = scenario(p);
    let clay = put(&mut g, p, "Clay Revenant", Zone::Hand);
    cast(&mut g, clay, None);
    settle(&mut g);
    assert!(g.object_view(clay).tapped);
    g.move_object(clay, Zone::Graveyard);
    activate(&mut g, clay, 0);
    settle(&mut g);
    assert_eq!(g.object_view(clay).zone, Zone::Hand);
    for (name, cost, keys) in [
        ("Ashnod's Harvester", [0, 0, 1, 0, 0, 1], Keywords::NONE),
        ("Scrapwork Rager", [0, 0, 1, 0, 0, 3], Keywords::NONE),
        ("Mishra's Juggernaut", [0, 0, 0, 1, 0, 5], Keywords::TRAMPLE),
        (
            "Heavyweight Demolisher",
            [0, 0, 0, 2, 0, 6],
            Keywords::MENACE,
        ),
        ("Scrapwork Mutt", [0, 0, 0, 1, 0, 1], Keywords::NONE),
        (
            "Phyrexian Dragon Engine",
            [0, 0, 0, 2, 0, 3],
            Keywords::DOUBLE_STRIKE,
        ),
        ("Mishra's Research Desk", [0, 0, 0, 1, 0, 1], Keywords::NONE),
    ] {
        let mut g = scenario(p);
        let id = put(&mut g, p, name, Zone::Graveyard);
        g.state.players[p.index()].mana = cost;
        activate(&mut g, id, u16::from(name == "Mishra's Research Desk"));
        for _ in 0..14 {
            if g.state.stack.is_empty()
                && g.state.pending == Pending::Priority
                && g.state.resolving.is_none()
            {
                break;
            }
            choose(&mut g, |a| {
                matches!(
                    a,
                    Action::Pass
                        | Action::PutTrigger { .. }
                        | Action::ChooseOptional { accept: false }
                )
            });
        }
        assert_eq!(g.object_view(id).zone, Zone::Battlefield, "{name}");
        assert!(g.keywords(id).contains(keys.union(Keywords::HASTE)));
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert!(g.object_view(id).exile_on_exit);
        if name == "Scrapwork Rager" {
            assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
            assert_eq!(g.state.players[p.index()].life, 19);
        }
        g.move_object(id, Zone::Hand);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
}

#[test]
fn the_shadow_pumps_and_exiles_only_opposing_dying_creatures() {
    let p = Player::P0;
    let mut g = scenario(p);
    let shadow = put(&mut g, p, "Misery's Shadow", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let mine = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    activate(&mut g, shadow, 0);
    settle(&mut g);
    assert_eq!(stats(&g, shadow), (3, 3));
    g.finish_cleanup();
    assert_eq!(stats(&g, shadow), (2, 2));
    g.sacrifice_batch(&[(p, mine), (p.other(), foe)]);
    assert_eq!(g.object_view(foe).zone, Zone::Exile);
    assert_eq!(g.object_view(mine).zone, Zone::Graveyard);
}

#[test]
fn dragon_engine_and_scrapwork_mutt_discard_only_when_the_option_is_taken() {
    let p = Player::P1;
    for (name, expected) in [("Phyrexian Dragon Engine", 3), ("Scrapwork Mutt", 1)] {
        let mut g = scenario(p);
        let card = put(&mut g, p, name, Zone::Graveyard);
        let hand = put(&mut g, p, "Forest", Zone::Hand);
        activate(&mut g, card, 0);
        let accept = if expected == 3 {
            Action::ChooseOptional { accept: true }
        } else {
            Action::Discard { card: hand }
        };
        advance_to(&mut g, &accept);
        act(&mut g, accept);
        if expected == 3 {
            act(&mut g, Action::Discard { card: hand });
        }
        settle(&mut g);
        assert_eq!(g.object_view(hand).zone, Zone::Graveyard);
        assert_eq!(g.hand_count(p), expected);
    }
}

#[test]
fn research_desk_and_feldon_allow_only_one_card_from_the_exact_exile_batch() {
    let p = Player::P1;
    for name in ["Mishra's Research Desk", "Feldon, Ronom Excavator"] {
        let mut g = scenario(p);
        let id = put(&mut g, p, name, Zone::Battlefield);
        let top = put(&mut g, p, "Mountain", Zone::Library);
        let next = put(&mut g, p, "Island", Zone::Library);
        if name == "Mishra's Research Desk" {
            activate(&mut g, id, 0);
        } else {
            let keys = Keywords::HASTE.union(Keywords::CANT_BLOCK);
            assert!(g.keywords(id).contains(keys));
            let burn = put(&mut g, p.other(), "Shock", Zone::Library);
            g.apply_damage_batch(&[DamageEvent {
                source: g.damage_source(burn),
                target: Target::Card(id),
                amount: 2,
                combat: false,
                preventable: true,
            }]);
            g.state_based_actions();
            g.prepare_triggers();
        }
        for _ in 0..12 {
            if matches!(g.state.pending, Pending::MilledSelection { .. }) {
                break;
            }
            choose(&mut g, |a| {
                matches!(a, Action::Pass | Action::PutTrigger { .. })
            });
        }
        let selection = Action::SelectMilled {
            object: g.object_ref(top),
        };
        act(&mut g, selection);
        if g.legal_actions().contains(&Action::FinishMilledSelection) {
            act(&mut g, Action::FinishMilledSelection);
        }
        settle(&mut g);
        assert_eq!(g.object_view(next).zone, Zone::Exile);
        assert!(!g.legal_actions().contains(&Action::PlayLand { card: next }));
        act(&mut g, Action::PlayLand { card: top });
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
}

#[test]
fn upkeep_and_end_step_check_what_actually_was_played_and_dryads_scale_with_x() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Visions of Phyrexia", Zone::Battlefield);
    let land = put(&mut g, p, "Mountain", Zone::Library);
    g.begin_step(Step::Upkeep);
    g.give_priority();
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Exile);
    g.begin_step(Step::Main1);
    g.give_priority();
    let mut played = g.clone();
    act(&mut played, Action::PlayLand { card: land });
    for (branch, count) in [(&mut g, 1), (&mut played, 0)] {
        branch.begin_step(Step::End);
        branch.give_priority();
        branch.prepare_triggers();
        settle(branch);
        assert_eq!(branch.controlled_token_ids(p).count(), count);
    }
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Awaken the Woods", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, Action::ChooseX { value: 3 });
    pay(&mut g);
    settle(&mut g);
    let ids: Vec<_> = g.controlled_token_ids(p).collect();
    assert_eq!(ids.len(), 3);
    for id in ids {
        let v = g.object_view(id);
        assert_eq!((v.kinds, v.power, v.toughness), (3, 1, 1));
        assert!(v.has_subtype("Forest") && v.has_subtype("Dryad"));
        assert_eq!(v.colors, 16);
    }
}

#[test]
fn the_attacking_construct_exiles_a_graveyard_card_and_the_upkeep_and_attack_requirements_apply() {
    let p = Player::P0;
    let mut g = scenario(p);
    let harvester = put(&mut g, p, "Ashnod's Harvester", Zone::Battlefield);
    let juggernaut = put(&mut g, p, "Mishra's Juggernaut", Zone::Battlefield);
    let grave = put(&mut g, p.other(), "Forest", Zone::Graveyard);
    assert!(g.attacks_each_combat(juggernaut));
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: harvester });
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: juggernaut });
    act(&mut g, Action::FinishAttackers);
    resolve_at(&mut g, Target::Card(grave));
    assert_eq!(g.object_view(grave).zone, Zone::Exile);
    let mut g = scenario(p);
    let source = put(&mut g, p, "Heavyweight Demolisher", Zone::Battlefield);
    g.begin_step(Step::Upkeep);
    g.give_priority();
    g.prepare_triggers();
    let decline = Action::DeclineResolutionMana;
    advance_to(&mut g, &decline);
    let mut paid = g.clone();
    act(&mut g, decline);
    settle(&mut g);
    assert!(g.object_view(source).tapped);
    act(
        &mut paid,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    settle(&mut paid);
    assert!(!paid.object_view(source).tapped);
}
