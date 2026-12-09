use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn enter(game: &mut Game, player: Player, name: &str) -> CardId {
    let id = put(game, player, name, Zone::Hand);
    game.move_object(id, Zone::Battlefield);
    game.prepare_triggers();
    id
}

fn target(game: &mut Game, id: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn fog_counts_both_sides_and_prevents_small_combat_sources() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Fog of War", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
    for (growth, expected) in [(0, 22), (2, 18)] {
        g.state.objects[bear as usize].growth.power = growth;
        let damage = DamageEvent {
            source: g.damage_source(bear),
            target: Target::Player(p),
            amount: 2 + growth,
            combat: true,
            preventable: true,
        };
        g.apply_damage_batch(&[damage]);
        g.advance_replacements(false);
        assert_eq!(g.state.players[p.index()].life, expected);
    }
}

#[test]
fn courser_draw_requires_creatures_at_both_checks() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Gaea's Courser", Zone::Battlefield);
    let mut last = 0;
    for _ in 0..3 {
        last = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    }
    for _ in 0..4 {
        if g.state.pending == Pending::Attackers {
            break;
        }
        act(&mut g, Action::Pass);
    }
    act(&mut g, Action::Attack { card: source });
    act(&mut g, Action::FinishAttackers);
    let mut removed = g.clone();
    removed.move_object(last, Zone::Exile);
    settle(&mut g);
    settle(&mut removed);
    assert_eq!(g.hand_count(p), 1);
    assert_eq!(removed.hand_count(p), 0);
}

#[test]
fn gift_and_pallbearer_affect_current_creatures() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let gift = put(&mut g, p, "Gaea's Gift", Zone::Hand);
    cast(&mut g, gift, Some(Target::Card(bear)));
    settle(&mut g);
    let granted = Keywords::REACH
        .union(Keywords::HEXPROOF)
        .union(Keywords::INDESTRUCTIBLE)
        .union(Keywords::TRAMPLE);
    assert!(g.object_view(bear).keywords.contains(granted));
    assert_eq!(stats(&g, bear), (3, 3));
    let pall = enter(&mut g, p, "Gnarlroot Pallbearer");
    target(&mut g, bear);
    put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    put(&mut g, p, "Hill Giant", Zone::Graveyard);
    settle(&mut g);
    assert_eq!(stats(&g, bear), (5, 5));
    assert!(g.object_view(pall).keywords.contains(Keywords::TRAMPLE));
    g.finish_cleanup();
    assert_eq!(stats(&g, bear), (3, 3));
    assert!(!g.object_view(bear).keywords.contains(Keywords::HEXPROOF));
}

#[test]
fn recluse_and_drake_bottom_only_eligible_graveyard_objects() {
    let p = Player::P0;
    for (name, death, words) in [
        (
            "Hoarding Recluse",
            true,
            Keywords::REACH.union(Keywords::DEATHTOUCH),
        ),
        (
            "Swiftgear Drake",
            false,
            Keywords::FLYING.union(Keywords::HASTE),
        ),
    ] {
        let mut g = scenario(p);
        let other = put(&mut g, p.other(), "Island", Zone::Graveyard);
        let source = if death {
            let id = put(&mut g, p, name, Zone::Battlefield);
            assert!(g.object_view(id).keywords.contains(words));
            g.move_object(id, Zone::Graveyard);
            g.prepare_triggers();
            id
        } else {
            let id = enter(&mut g, p, name);
            assert!(g.object_view(id).keywords.contains(words));
            id
        };
        if death {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(source),
                },
            );
        }
        let mut skip = g.clone();
        act(&mut skip, Action::FinishTargets);
        settle(&mut skip);
        assert_eq!(skip.object_view(other).zone, Zone::Graveyard);
        target(&mut g, other);
        settle(&mut g);
        assert_eq!(
            g.state.players[p.other().index()].library.first(),
            Some(&other)
        );
    }
}

#[test]
fn baloth_replaces_opposing_discard_with_entry_life() {
    let p = Player::P0;
    for cause in [p, p.other()] {
        let mut g = scenario(p);
        let id = put(&mut g, p, "Obstinate Baloth", Zone::Hand);
        g.discard_batch_caused(&[id], None, Some(cause));
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(
            g.object_view(id).zone,
            if cause == p {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(
            g.state.players[p.index()].life,
            if cause == p { 20 } else { 24 }
        );
    }
}

#[test]
fn artifact_entries_trigger_patrol_dissident_and_steelseeker() {
    let p = Player::P0;
    for name in [
        "Perimeter Patrol",
        "Yotian Dissident",
        "Sarinth Steelseeker",
    ] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Battlefield);
        let initial = stats(&g, source);
        enter(&mut g, p.other(), "Goldvein Pick");
        settle(&mut g);
        assert_eq!(stats(&g, source), initial);
        let top = put(&mut g, p, "Island", Zone::Library);
        enter(&mut g, p, "Goldvein Pick");
        match name {
            "Perimeter Patrol" => {
                settle(&mut g);
                assert_eq!(stats(&g, source), (initial.0 + 1, initial.1));
            }
            "Yotian Dissident" => {
                target(&mut g, source);
                settle(&mut g);
                assert_eq!(g.object_view(source).counters.get(CounterKind::PlusOne), 1);
            }
            _ => {
                act(&mut g, Action::Pass);
                act(&mut g, Action::Pass);
                assert!(g.observe(p.other()).library_selection.is_none());
                act(&mut g, Action::SelectLibrary { card: top });
                act(&mut g, Action::FinishLibrarySelection);
                assert_eq!(g.object_view(top).zone, Zone::Hand);
            }
        }
    }
}

#[test]
fn shoot_down_exiles_eligible_types_and_checks_flying() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut g, p.other(), "Candy Trail", Zone::Battlefield);
    let flying = put(&mut g, p.other(), "Swiftgear Drake", Zone::Battlefield);
    let spell = put(&mut g, p, "Shoot Down", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    for id in [artifact, flying] {
        let mut branch = g.clone();
        target(&mut branch, id);
        if branch.state.announcing.is_some() {
            pay(&mut branch);
        }
        settle(&mut branch);
        assert_eq!(branch.object_view(id).zone, Zone::Exile);
    }
}

#[test]
fn honor_guard_wards_opposing_spells() {
    let p = Player::P0;
    let mut g = scenario(p);
    let guard = put(&mut g, p.other(), "Tomakul Honor Guard", Zone::Battlefield);
    let burn = put(&mut g, p, "Shock", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    cast(&mut g, burn, Some(Target::Card(guard)));
    assert_eq!(g.state.stack.len(), 2);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::DeclineResolutionMana);
    settle(&mut g);
    assert_eq!(g.object_view(guard).zone, Zone::Battlefield);
    assert_eq!(g.object_view(guard).damage, 0);
}

#[test]
fn harvest_recovers_only_a_permanent_from_this_mill() {
    let p = Player::P0;
    let mut g = scenario(p);
    let stale = put(&mut g, p, "Island", Zone::Graveyard);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let opt = put(&mut g, p, "Opt", Zone::Library);
    let harvest = put(&mut g, p, "Wasteful Harvest", Zone::Hand);
    cast(&mut g, harvest, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    for id in [stale, opt] {
        let object = g.object_ref(id);
        reject(
            &mut g,
            Action::RecoverMilled {
                object: Some(object),
            },
        );
    }
    let mut skip = g.clone();
    act(&mut skip, Action::RecoverMilled { object: None });
    assert_eq!(skip.object_view(bear).zone, Zone::Graveyard);
    let object = g.object_ref(bear);
    act(
        &mut g,
        Action::RecoverMilled {
            object: Some(object),
        },
    );
    assert_eq!(g.object_view(bear).zone, Zone::Hand);
}

#[test]
fn vanguard_pumps_any_creature_for_each_controlled_entrant() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let vanguard = enter(&mut g, p, "Fallaji Vanguard");
    target(&mut g, bear);
    settle(&mut g);
    assert!(
        g.object_view(vanguard)
            .keywords
            .contains(Keywords::FIRST_STRIKE)
    );
    assert_eq!(stats(&g, bear), (4, 2));
    enter(&mut g, p, "Grizzly Bears");
    target(&mut g, bear);
    settle(&mut g);
    assert_eq!(stats(&g, bear), (6, 2));
}

#[test]
fn legions_exiles_only_the_targets_controllers_namesakes() {
    let p = Player::P0;
    let mut g = scenario(p);
    let target = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let group = [TokenGroupView {
        token: Card::GrizzlyBears,
        amount: 1,
        tapped: false,
    }];
    let recipes = [Some(CopyRecipe::new(Card::GrizzlyBears))];
    let own = g.create_copy_groups_inner(p, &group, &recipes, None)[0];
    assert!(!g.advance_entries());
    let enemy = g.create_copy_groups_inner(p.other(), &group, &recipes, None)[0];
    assert!(!g.advance_entries());
    let spell = put(&mut g, p, "Legions to Ashes", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(target)));
    settle(&mut g);
    assert_eq!(g.object_view(target).zone, Zone::Exile);
    assert_ne!(g.object_view(enemy.card).zone, Zone::Battlefield);
    assert_eq!(g.object_view(own.card).zone, Zone::Battlefield);
}

#[test]
fn greatwurm_and_retrieval_unit_create_tapped_powerstones() {
    let p = Player::P0;
    let mut g = scenario(p);
    let wurm = put(&mut g, p, "Sarinth Greatwurm", Zone::Battlefield);
    assert!(g.object_view(wurm).keywords.contains(Keywords::TRAMPLE));
    for (player, name, expected) in [
        (p, "Stone Retrieval Unit", 1),
        (p.other(), "Island", 2),
        (p, "Forest", 3),
    ] {
        enter(&mut g, player, name);
        settle(&mut g);
        let objects = g.observe(p).objects;
        let tokens: Vec<_> = objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield && o.card == Card::from_catalogue_id(6972))
            .collect();
        assert_eq!(tokens.len(), expected);
        assert!(tokens.iter().all(|o| o.tapped && o.controller == p));
    }
}

#[test]
fn iconoclast_creates_artifact_soldiers_on_noncreature_cast() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Third Path Iconoclast", Zone::Battlefield);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(p.other())));
    settle(&mut g);
    let token = g
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.card == Card::from_catalogue_id(6973))
        .unwrap();
    assert!(token.is_creature() && token.is_token() && token.has_subtype("Soldier"));
    assert_eq!(token.kinds & 16, 16);
    assert_eq!(stats(&g, token.id), (1, 1));
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, bear, None);
    assert_eq!(g.state.stack.len(), 1);
}

#[test]
fn sentinel_distinguishes_opposing_nonbasic_lands() {
    let p = Player::P0;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Spectrum Sentinel", Zone::Battlefield);
    assert!(
        g.object_view(id)
            .keywords
            .contains(Keywords::PROTECTION_MULTICOLORED)
    );
    for (player, name, life) in [
        (p, "Evolving Wilds", 20),
        (p.other(), "Island", 20),
        (p.other(), "Evolving Wilds", 21),
    ] {
        enter(&mut g, player, name);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, life);
    }
}
