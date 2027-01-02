//! Combat restrictions, sacrifice costs and cards that change hands.
use crate::{
    flows::advance,
    forks::{aim, branch},
    passes,
    support::*,
    ths_green_gold_cards::*,
};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

#[test]
fn mender_may_recover_an_enchantment_or_a_creature_but_the_lock_can_stop_resolution() {
    let mut g = scenario(P);
    let mender = put(&mut g, P, "Pharika's Mender", Hand);
    let creature = put(&mut g, P, "Bear Cub", Graveyard);
    let enchantment = put(&mut g, P, "Glorious Anthem", Graveyard);
    let land = put(&mut g, P, "Forest", Graveyard);
    let foreign = put(&mut g, Q, "Bear Cub", Graveyard);
    cast(&mut g, mender, None);
    let mut locked = g.clone();
    put(&mut locked, Q, "Underworld Cerberus", Battlefield);
    settle(&mut locked);
    assert_eq!(locked.object_view(mender).zone, Battlefield);
    assert_eq!(locked.object_view(creature).zone, Graveyard);
    assert_eq!(locked.object_view(enchantment).zone, Graveyard);
    passes(&mut g);
    reject(&mut g, target(land));
    reject(&mut g, target(foreign));
    for id in [creature, enchantment] {
        let mut c = g.clone();
        branch(&mut c, target(id));
        let mut blocked = c.clone();
        put(&mut blocked, Q, "Underworld Cerberus", Battlefield);
        settle(&mut blocked);
        assert_eq!(blocked.object_view(id).zone, Graveyard);
        passes(&mut c);
        for accept in [true, false] {
            let mut choice = c.clone();
            branch(&mut choice, Action::ChooseOptional { accept });
            settle(&mut choice);
            assert_eq!(
                choice.object_view(id).zone,
                if accept { Hand } else { Graveyard }
            );
        }
    }
}

#[test]
fn cerberus_demands_three_blockers_and_returns_creatures_to_both_players_when_it_dies() {
    let mut g = scenario(P);
    let dog = put(&mut g, P, "Underworld Cerberus", Battlefield);
    let [a, b, c] = [(); 3].map(|_| put(&mut g, Q, "Bear Cub", Battlefield));
    let mut combat = g.clone();
    attackers(&mut combat, &[dog]);
    passes(&mut combat);
    let mut none = combat.clone();
    branch(&mut none, Action::FinishBlockers);
    for id in [a, b] {
        act(&mut combat, block(id, dog));
        reject(&mut combat, Action::FinishBlockers);
    }
    branch(&mut combat, block(c, dog));
    branch(&mut combat, Action::FinishBlockers);
    let own = put(&mut g, P, "Grizzly Bears", Graveyard);
    let enemy = put(&mut g, Q, "Hill Giant", Graveyard);
    let artifact = put(&mut g, Q, "Mind Stone", Graveyard);
    let return_spell = put(&mut g, P, "Raise Dead", Hand);
    reject(&mut g, Action::AnnounceCast { card: return_spell });
    let murder = put(&mut g, P, "Murder", Hand);
    cast(&mut g, murder, Some(Target::Card(dog)));
    passes(&mut g);
    assert_eq!(g.object_view(dog).zone, Graveyard);
    let mut gone = g.clone();
    gone.move_object(dog, Hand);
    settle(&mut gone);
    assert_eq!(gone.object_view(dog).zone, Hand);
    for id in [own, enemy] {
        assert_eq!(gone.object_view(id).zone, Hand);
    }
    settle(&mut g);
    assert_eq!(g.object_view(dog).zone, Exile);
    for (id, p) in [(own, P), (enemy, Q)] {
        assert_eq!(g.object_view(id).zone, Hand);
        assert_eq!(g.object_view(id).owner, p);
    }
    assert_eq!(g.object_view(artifact).zone, Graveyard);
    g.move_object(own, Graveyard);
    cast(&mut g, return_spell, Some(Target::Card(own)));
    settle(&mut g);
    assert_eq!(g.object_view(own).zone, Hand);
}

fn sacrifice(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    branch(g, Action::ChooseAdditionalCost { object });
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

#[test]
fn tymaret_sacrifices_another_creature_to_hit_then_a_creature_to_return_this_exact_card() {
    let mut g = scenario(P);
    let king = put(&mut g, P, "Tymaret, the Murder King", Battlefield);
    let other = put(&mut g, P, "Bear Cub", Battlefield);
    let foreign = put(&mut g, Q, "Bear Cub", Battlefield);
    let walker = put(&mut g, Q, "Kiora, the Crashing Wave", Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 3);
    g.state.players[P.index()].mana = [0, 0, 0, 1, 0, 1];
    reject(&mut g, ability(king, 1));
    act(&mut g, ability(king, 0));
    reject(&mut g, target(foreign));
    let mut alternate = g.clone();
    aim(&mut alternate, Target::Card(walker));
    sacrifice(&mut alternate, other);
    settle(&mut alternate);
    assert_eq!(alternate.counter_count(walker, CounterKind::Loyalty), 1);
    aim(&mut g, Target::Player(Q));
    for id in [king, foreign] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    sacrifice(&mut g, other);
    assert_eq!(g.object_view(other).zone, Graveyard);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 18);
    g.move_object(king, Graveyard);
    let fodder = put(&mut g, P, "Grizzly Bears", Battlefield);
    g.state.players[P.index()].mana = [0, 0, 1, 0, 0, 1];
    reject(&mut g, ability(king, 0));
    act(&mut g, ability(king, 1));
    sacrifice(&mut g, fodder);
    assert_eq!(g.object_view(fodder).zone, Graveyard);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    let mut stale = g.clone();
    stale.move_object(king, Hand);
    stale.move_object(king, Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(king).zone, Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(king).zone, Hand);
}

#[test]
fn reaper_keeps_its_activated_keywords_until_cleanup_and_scries_only_for_others() {
    let mut g = scenario(Q);
    let body = put(&mut g, Q, "Reaper of the Wilds", Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let spell = put(&mut g, Q, "Murder", Hand);
    let top = put(&mut g, Q, "Mountain", Library);
    let both = Keywords::DEATHTOUCH.union(Keywords::HEXPROOF);
    g.state.players[Q.index()].mana = [0, 0, 1, 0, 1, 1];
    activate(&mut g, body, 0, &[]);
    settle(&mut g);
    assert!(g.keywords(body).contains(Keywords::DEATHTOUCH));
    assert!(!g.keywords(body).contains(Keywords::HEXPROOF));
    activate(&mut g, body, 1, &[]);
    settle(&mut g);
    assert!(g.keywords(body).contains(both));
    assert_eq!(g.state.players[Q.index()].mana, [0; 6]);
    g.state.players[Q.index()].mana = [0, 0, 2, 0, 0, 1];
    let mut own = g.clone();
    cast(&mut own, spell, Some(Target::Card(body)));
    settle(&mut own);
    assert_eq!(own.object_view(body).zone, Graveyard);
    assert!(own.observe(Q).library_choice.is_none());
    cast(&mut g, spell, Some(Target::Card(bear)));
    passes(&mut g);
    passes(&mut g);
    assert_eq!(g.observe(Q).library_choice.unwrap().remaining[0].id, top);
    assert!(g.observe(P).library_choice.is_none());
    branch(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].library.first(), Some(&top));
    end(&mut g);
    assert!(!g.keywords(body).contains(Keywords::DEATHTOUCH));
    assert!(!g.keywords(body).contains(Keywords::HEXPROOF));
}

#[test]
fn a_sweep_queues_a_separate_scry_for_each_other_death_even_after_cerberus_returns_reaper() {
    let mut g = scenario(P);
    let reaper = put(&mut g, P, "Reaper of the Wilds", Battlefield);
    let dog = put(&mut g, Q, "Underworld Cerberus", Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Battlefield);
    let second = put(&mut g, P, "Island", Library);
    let first = put(&mut g, P, "Mountain", Library);
    let wrath = put(&mut g, P, "Day of Judgment", Hand);
    cast(&mut g, wrath, None);
    advance(&mut g, |g| {
        g.state.pending == Pending::Priority && g.state.stack.len() == 3
    });
    assert_eq!(g.state.stack.last().unwrap().controller, Q);
    passes(&mut g);
    assert_eq!(g.object_view(dog).zone, Exile);
    assert_eq!(g.object_view(reaper).zone, Hand);
    assert_eq!(g.object_view(bear).zone, Hand);
    for card in [first, second] {
        passes(&mut g);
        let choice = g.observe(P).library_choice.unwrap();
        assert_eq!(choice.remaining.len(), 1);
        assert_eq!(choice.remaining[0].id, card);
        assert!(g.observe(Q).library_choice.is_none());
        branch(
            &mut g,
            Action::ArrangeLibrary {
                card,
                destination: LibraryDestination::Bottom,
            },
        );
    }
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].library.first(), Some(&second));
}

#[test]
fn steam_augury_publicly_splits_five_or_fewer_and_the_opponent_can_choose_an_empty_pile() {
    for count in [3, 5] {
        let mut g = scenario(P);
        if count < 5 {
            for id in g.state.players[P.index()].library.clone() {
                g.move_object(id, Exile);
            }
        }
        let names = ["Bear Cub", "Shock", "Island", "Grizzly Bears", "Divination"];
        let ids: Vec<_> = names[..count]
            .iter()
            .map(|name| put(&mut g, P, name, Library))
            .collect();
        let spell = put(&mut g, P, "Steam Augury", Hand);
        cast(&mut g, spell, None);
        passes(&mut g);
        for p in [P, Q] {
            assert_eq!(g.observe(p).zone_reveals.len(), count);
        }
        for &id in ids.iter().rev() {
            assert_eq!(g.actor(), Some(P));
            let pile = if count == 5 && id == ids[2] {
                LibraryPile::First
            } else {
                LibraryPile::Second
            };
            let object = g.object_ref(id);
            act(&mut g, Action::AssignLibraryPile { object, pile });
        }
        assert_eq!(g.actor(), Some(Q));
        for pile in [LibraryPile::First, LibraryPile::Second] {
            let mut played = g.clone();
            branch(&mut played, Action::ChooseLibraryPile { pile });
            settle(&mut played);
            for &id in &ids {
                let first = count == 5 && id == ids[2];
                let chosen = first == (pile == LibraryPile::First);
                assert_eq!(
                    played.object_view(id).zone,
                    if chosen { Hand } else { Graveyard }
                );
            }
        }
    }
}

#[test]
fn horse_changes_controller_without_targeting_then_gives_a_soldier_to_its_owner() {
    let mut g = scenario(P);
    put(&mut g, Q, "Aegis of the Gods", Battlefield);
    let horse = put(&mut g, P, "Akroan Horse", Hand);
    cast(&mut g, horse, None);
    passes(&mut g);
    assert_eq!(g.object_view(horse).controller, P);
    settle(&mut g);
    assert_eq!(g.object_view(horse).controller, Q);
    assert!(g.keywords(horse).contains(Keywords::DEFENDER));
    assert_eq!(stats(&g, horse), (0, 4));
    end(&mut g);
    assert_eq!(g.state.active, Q);
    let mut gone = g.clone();
    gone.move_object(horse, Graveyard);
    settle(&mut gone);
    assert!(gone.observe(P).objects.iter().any(|o| {
        o.zone == Battlefield
            && o.is_token()
            && o.has_subtype("Soldier")
            && o.owner == P
            && o.controller == P
    }));
    settle(&mut g);
    let soldiers: Vec<_> = g
        .observe(P)
        .objects
        .into_iter()
        .filter(|o| o.zone == Battlefield && o.is_token() && o.has_subtype("Soldier"))
        .collect();
    assert_eq!(soldiers.len(), 1);
    let token = &soldiers[0];
    assert_eq!(
        (
            token.power,
            token.toughness,
            token.colors,
            token.controller,
            token.owner
        ),
        (1, 1, colors::WHITE, P, P)
    );
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::Attack { card: horse });
}

#[test]
fn flamecast_wheel_pays_and_sacrifices_before_its_three_damage_and_never_tracks_a_blink() {
    let mut g = scenario(Q);
    let wheel = put(&mut g, Q, "Flamecast Wheel", Battlefield);
    let enemy = put(&mut g, P, "Hill Giant", Battlefield);
    g.state.players[Q.index()].mana = [0, 0, 0, 0, 0, 4];
    reject(&mut g, ability(wheel, 0));
    g.state.players[Q.index()].mana[5] = 5;
    act(&mut g, ability(wheel, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    aim(&mut g, Target::Card(enemy));
    pay(&mut g);
    assert_eq!(g.object_view(wheel).zone, Graveyard);
    assert_eq!(g.state.players[Q.index()].mana, [0; 6]);
    assert_eq!(g.object_view(enemy).damage, 0);
    let mut stale = g.clone();
    stale.move_object(enemy, Hand);
    stale.move_object(enemy, Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(enemy).zone, Battlefield);
    assert_eq!(stale.object_view(enemy).damage, 0);
    assert_eq!(stale.object_view(wheel).zone, Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Graveyard);
}

#[test]
fn witches_eye_taps_the_bearer_and_its_controller_scries_after_the_equipment_leaves() {
    let mut g = scenario(P);
    let eye = put(&mut g, P, "Witches' Eye", Battlefield);
    let host = put(&mut g, P, "Bear Cub", Battlefield);
    let top = put(&mut g, P, "Island", Library);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    activate(&mut g, eye, 0, &[host]);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana[5], 1);
    let action = Action::AnnounceAttachedAbility {
        grantor: g.object_ref(eye),
        ability: 1,
    };
    g.state.objects[host as usize].summoning_sick = true;
    reject(&mut g, action.clone());
    g.state.objects[host as usize].summoning_sick = false;
    g.change_controller(g.object_ref(eye), Q);
    branch(&mut g, action);
    pay(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert!(g.object_view(host).tapped);
    assert!(!g.object_view(eye).tapped);
    g.move_object(eye, Graveyard);
    passes(&mut g);
    assert!(g.observe(Q).library_choice.is_none());
    assert_eq!(g.observe(P).library_choice.unwrap().remaining[0].id, top);
    for destination in [LibraryDestination::Top, LibraryDestination::Bottom] {
        let mut c = g.clone();
        branch(
            &mut c,
            Action::ArrangeLibrary {
                card: top,
                destination,
            },
        );
        let library = &c.state.players[P.index()].library;
        assert_eq!(
            if destination == LibraryDestination::Top {
                library.last()
            } else {
                library.first()
            },
            Some(&top)
        );
    }
}
