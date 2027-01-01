use crate::{forks::branch, support::*};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn expire(g: &mut Game) {
    g.state.step = Step::End;
    g.give_priority();
    passes(g);
}
fn play(g: &mut Game, name: &str, target: Option<CardId>) -> CardId {
    let id = put(g, P, name, Zone::Hand);
    cast(g, id, target.map(Target::Card));
    id
}
fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}
fn aim(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}
fn attack(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}
fn block(blocker: CardId, attacker: CardId) -> Action {
    Action::Block { blocker, attacker }
}

#[test]
fn aggression_and_finality_allow_one_lethal_damage_then_trample_through() {
    let mut g = scenario(P);
    let aggression = put(&mut g, P, "Archetype of Aggression", Zone::Battlefield);
    let finality = put(&mut g, P, "Archetype of Finality", Zone::Battlefield);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    for id in [aggression, finality, attacker] {
        assert!(
            g.keywords(id)
                .contains(Keywords::DEATHTOUCH.union(Keywords::TRAMPLE))
        );
    }
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(aggression), Q);
    assert!(stolen.keywords(blocker).contains(Keywords::TRAMPLE));
    assert!(!stolen.keywords(attacker).contains(Keywords::TRAMPLE));
    let mut opposed = g.clone();
    put(
        &mut opposed,
        Q,
        "Archetype of Aggression",
        Zone::Battlefield,
    );
    put(&mut opposed, Q, "Archetype of Finality", Zone::Battlefield);
    for id in [aggression, finality, attacker, blocker] {
        assert!(!opposed.keywords(id).contains(Keywords::DEATHTOUCH));
        assert!(!opposed.keywords(id).contains(Keywords::TRAMPLE));
    }
    attack(&mut g, &[attacker]);
    passes(&mut g);
    act(&mut g, block(blocker, attacker));
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.damage_assignment_range().unwrap().minimum, 1);
    branch(
        &mut g,
        Action::AssignDamage {
            target: Target::Card(blocker),
            amount: 1,
        },
    );
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(g.state.players[Q.index()].life, 18);
}

#[test]
fn finality_prevents_only_necrobites_keyword_and_does_not_erase_printed_abilities() {
    let mut g = scenario(P);
    let source = put(&mut g, Q, "Archetype of Finality", Zone::Battlefield);
    let rats = put(&mut g, P, "Typhoid Rats", Zone::Battlefield);
    let cub = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    assert!(!g.keywords(rats).contains(Keywords::DEATHTOUCH));
    play(&mut g, "Necrobite", Some(cub));
    settle(&mut g);
    g.move_object(source, Zone::Exile);
    assert!(g.keywords(rats).contains(Keywords::DEATHTOUCH));
    assert!(!g.keywords(cub).contains(Keywords::DEATHTOUCH));
    play(&mut g, "Murder", Some(cub));
    settle(&mut g);
    assert!(g.on_battlefield(cub) && g.object_view(cub).tapped);
}

#[test]
fn adept_forces_one_private_discard_through_hexproof_even_if_the_spell_is_countered() {
    let mut g = scenario(P);
    let adept = put(&mut g, P, "Ashiok's Adept", Zone::Battlefield);
    put(&mut g, Q, "Leyline of Sanctity", Zone::Battlefield);
    let first = put(&mut g, Q, "Island", Zone::Hand);
    let other = put(&mut g, Q, "Swamp", Zone::Hand);
    let spell = play(&mut g, "Giant Growth", Some(adept));
    assert_eq!(g.state.stack.len(), 2);
    let counter = put(&mut g, P, "Negate", Zone::Hand);
    cast(&mut g, counter, Some(Target::Spell(spell)));
    passes(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    assert!(g.observe(P).known_hand.is_empty());
    branch(&mut g, Action::Discard { card: first });
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    assert_eq!(g.object_view(other).zone, Zone::Hand);
    assert_eq!(stats(&g, adept), (1, 3));
    let opposing = put(&mut g, Q, "Giant Growth", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, opposing, Some(Target::Card(adept)));
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.object_view(other).zone, Zone::Hand);
    g.move_object(other, Zone::Exile);
    play(&mut g, "Giant Growth", Some(adept));
    settle(&mut g);
    assert_eq!(stats(&g, adept), (7, 9));
}

#[test]
fn a_copy_targeting_the_adept_is_not_another_cast() {
    let mut g = scenario(P);
    let adept = put(&mut g, P, "Ashiok's Adept", Zone::Battlefield);
    let first = put(&mut g, Q, "Island", Zone::Hand);
    let other = put(&mut g, Q, "Swamp", Zone::Hand);
    play(&mut g, "Doublecast", None);
    settle(&mut g);
    play(&mut g, "Giant Growth", Some(adept));
    let mut copied = false;
    for _ in 0..18 {
        if g.state.stack.is_empty() && g.state.pending == Pending::Priority {
            break;
        }
        if g.legal_actions().contains(&Action::FinishStackTargets) {
            act(&mut g, Action::FinishStackTargets);
            copied = true;
        } else if g.legal_actions().contains(&Action::Discard { card: first }) {
            branch(&mut g, Action::Discard { card: first });
        } else {
            choose(&mut g, |a| {
                matches!(a, Action::Pass | Action::PutTrigger { .. })
            });
        }
    }
    assert!(copied);
    assert_eq!(stats(&g, adept), (7, 9));
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    assert_eq!(g.object_view(other).zone, Zone::Hand);
}

#[test]
fn conscriptor_can_ready_an_ally_or_borrow_an_enemy_before_the_triggering_spell() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let conscriptor = put(&mut g, P, "Akroan Conscriptor", Zone::Battlefield);
        let target = put(&mut g, owner, "Bear Cub", Zone::Battlefield);
        g.tap_objects_as(owner, &[target]);
        play(&mut g, "Giant Growth", Some(conscriptor));
        reject(&mut g, aim(conscriptor));
        branch(&mut g, aim(target));
        let mut lost = g.clone();
        lost.move_object(target, Zone::Exile);
        lost.move_object(target, Zone::Battlefield);
        settle(&mut lost);
        assert!(!lost.keywords(target).contains(Keywords::HASTE));
        assert_eq!(lost.object_view(target).controller, owner);
        passes(&mut g);
        assert_eq!(stats(&g, conscriptor), (3, 2));
        assert_eq!(g.object_view(target).controller, P);
        assert!(g.keywords(target).contains(Keywords::HASTE));
        assert!(!g.object_view(target).tapped);
        settle(&mut g);
        let mut combat = g.clone();
        attack(&mut combat, &[target]);
        expire(&mut g);
        assert!(!g.keywords(target).contains(Keywords::HASTE));
        assert_eq!(g.object_view(target).controller, owner);
    }
}

#[test]
fn brawler_needs_another_controlled_minotaur_only_as_blocks_are_declared() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Felhide Brawler", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Felhide Brawler", Zone::Battlefield);
    let mut alone = g.clone();
    attack(&mut alone, &[attacker]);
    passes(&mut alone);
    reject(&mut alone, block(blocker, attacker));
    let friend = put(&mut g, Q, "Universal Automaton", Zone::Battlefield);
    g.tap_objects_as(Q, &[friend]);
    attack(&mut g, &[attacker]);
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(friend), P);
    passes(&mut stolen);
    reject(&mut stolen, block(blocker, attacker));
    passes(&mut g);
    branch(&mut g, block(blocker, attacker));
    act(&mut g, Action::FinishBlockers);
    g.move_object(friend, Zone::Exile);
    passes(&mut g);
    assert_eq!(g.object_view(attacker).zone, Zone::Graveyard);
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(g.state.players[1].life, 20);
}

#[test]
fn temper_allows_other_blocks_and_does_not_undo_a_declared_block() {
    let mut g = scenario(P);
    let bearer = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    let aura = play(&mut g, "Fearsome Temper", Some(bearer));
    settle(&mut g);
    assert_eq!(stats(&g, bearer), (4, 4));
    let grant = Action::AnnounceAttachedAbility {
        grantor: g.object_ref(aura),
        ability: 0,
    };
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(bearer), Q);
    reject(&mut stolen, grant.clone());
    act(&mut stolen, Action::Pass);
    act(&mut stolen, grant.clone());
    attack(&mut g, &[bearer, other]);
    let mut early = g.clone();
    act(&mut early, grant.clone());
    act(&mut early, aim(blocker));
    act(
        &mut early,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 2],
        },
    );
    early.move_object(aura, Zone::Graveyard);
    settle(&mut early);
    assert_eq!(stats(&early, bearer), (2, 2));
    passes(&mut early);
    reject(&mut early, block(blocker, bearer));
    act(&mut early, block(blocker, other));
    passes(&mut g);
    act(&mut g, block(blocker, bearer));
    act(&mut g, Action::FinishBlockers);
    g.state.players[P.index()].mana = [0, 0, 0, 1, 0, 2];
    act(&mut g, grant);
    act(&mut g, aim(blocker));
    pay(&mut g);
    settle(&mut g);
    passes(&mut g);
    assert_eq!(g.object_view(blocker).damage, 4);
    assert_eq!(g.state.players[Q.index()].life, 17);
}

#[test]
fn forgestoker_only_fires_while_attacking_and_prevented_damage_still_shuts_off_one_combat() {
    let mut g = scenario(P);
    let dragon = put(&mut g, P, "Forgestoker Dragon", Zone::Battlefield);
    let later = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Air Elemental", Zone::Battlefield);
    assert!(g.keywords(dragon).contains(Keywords::FLYING));
    reject(&mut g, activate(dragon));
    let mut idle = g.clone();
    attack(&mut idle, &[later]);
    reject(&mut idle, activate(dragon));
    attack(&mut g, &[dragon]);
    let mut late = g.clone();
    passes(&mut late);
    act(&mut late, block(blocker, dragon));
    act(&mut late, Action::FinishBlockers);
    late.state.players[P.index()].mana = [0, 0, 0, 1, 0, 1];
    act(&mut late, activate(dragon));
    act(&mut late, aim(blocker));
    pay(&mut late);
    settle(&mut late);
    assert_eq!(late.object_view(blocker).damage, 1);
    passes(&mut late);
    assert_eq!(late.object_view(dragon).zone, Zone::Graveyard);
    assert_eq!(late.state.players[1].life, 20);
    g.add_counter(blocker, CounterKind::Shield, 1);
    act(&mut g, activate(dragon));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    let mut ally = g.clone();
    act(&mut ally, aim(later));
    pay(&mut ally);
    settle(&mut ally);
    assert_eq!(ally.object_view(later).damage, 1);
    branch(&mut g, aim(blocker));
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 1],
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(blocker).damage, 0);
    assert_eq!(
        g.observe(Q).cannot_block_this_combat,
        [g.object_ref(blocker)]
    );
    g.add_combat(false);
    passes(&mut g);
    reject(&mut g, block(blocker, dragon));
    act(&mut g, Action::FinishBlockers);
    for _ in 0..16 {
        if g.state.pending == Pending::Attackers {
            break;
        }
        act(&mut g, Action::Pass);
    }
    assert_eq!(g.state.pending, Pending::Attackers);
    assert!(g.observe(P).cannot_block_this_combat.is_empty());
    act(&mut g, Action::Attack { card: later });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    act(&mut g, block(blocker, later));
}

fn volley(g: &Game, id: CardId) -> Option<Action> {
    g.legal_actions().into_iter().find(
        |a| matches!(a,Action::AnnounceSelfGrantedAbility{source,..} if *source==g.object_ref(id)),
    )
}
fn ping(g: &mut Game, id: CardId, target: Target) {
    let grant = volley(g, id).unwrap();
    branch(g, grant);
    act(g, Action::ChooseTarget { target });
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    assert!(g.object_view(id).tapped);
    assert_eq!(g.state.stack.last().unwrap().source.unwrap().id, id);
    settle(g);
}

#[test]
fn volley_grants_the_present_cohort_one_turn_of_tap_damage_from_each_bearer() {
    let mut g = scenario(P);
    let rats = put(&mut g, P, "Typhoid Rats", Zone::Battlefield);
    let child = put(&mut g, P, "Child of Night", Zone::Battlefield);
    let stolen = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    let walker = put(&mut g, Q, "Sorin, Solemn Visitor", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    let fresh = play(&mut g, "Bear Cub", None);
    settle(&mut g);
    play(&mut g, "Lightning Volley", None);
    let entrant = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    settle(&mut g);
    let late = put(&mut g, P, "Air Elemental", Zone::Battlefield);
    for id in [fresh, enemy, late] {
        assert!(volley(&g, id).is_none());
    }
    assert!(volley(&g, stolen).is_some());
    g.change_controller(g.object_ref(stolen), Q);
    assert!(volley(&g, stolen).is_none());
    let mut changed = g.clone();
    changed.state.objects[stolen as usize].summoning_sick = false;
    act(&mut changed, Action::Pass);
    ping(&mut changed, stolen, Target::Player(P));
    assert_eq!(changed.state.players[P.index()].life, 19);
    ping(&mut g, rats, Target::Card(enemy));
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    ping(&mut g, child, Target::Player(Q));
    assert_eq!(g.state.players[P.index()].life, 21);
    assert_eq!(g.state.players[Q.index()].life, 19);
    let mut walker_line = g.clone();
    ping(&mut walker_line, entrant, Target::Card(walker));
    assert_eq!(walker_line.counter_count(walker, CounterKind::Loyalty), 3);
    assert!(volley(&g, entrant).is_some());
    expire(&mut g);
    assert!(g.observe(P).self_granted_abilities.is_none());
}

#[test]
fn stormcaller_attacks_at_once_and_scries_privately_for_blue_mana() {
    let mut g = scenario(P);
    let storm = play(&mut g, "Stormcaller of Keranos", None);
    settle(&mut g);
    let mut combat = g.clone();
    attack(&mut combat, &[storm]);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 1];
    reject(&mut g, activate(storm));
    g.state.players[0].mana = [0, 1, 0, 0, 0, 1];
    for _ in 1..g.state.players[0].library.len() {
        let id = g.top_library_card(P).unwrap();
        g.move_object(id, Zone::Exile);
    }
    let top = g.top_library_card(P).unwrap();
    let mut empty = g.clone();
    empty.move_object(top, Zone::Exile);
    act(&mut empty, activate(storm));
    pay(&mut empty);
    settle(&mut empty);
    assert!(empty.outcome().is_none());
    act(&mut g, activate(storm));
    pay(&mut g);
    passes(&mut g);
    assert!(g.observe(Q).library_choice.is_none());
    assert_eq!(g.observe(P).library_choice.unwrap().remaining.len(), 1);
    for place in [LibraryDestination::Bottom, LibraryDestination::Top] {
        let mut child = g.clone();
        let choice = child
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a,Action::ArrangeLibrary{destination,..} if *destination==place))
            .unwrap();
        branch(&mut child, choice);
        settle(&mut child);
        assert_eq!(child.top_library_card(P), Some(top));
    }
}

#[test]
fn archetype_keyword_queries_share_work_independently_of_attackers_and_provider_count() {
    let both = Keywords::TRAMPLE.union(Keywords::DEATHTOUCH);
    for (providers, width) in [
        (1, 40),
        (1, 171),
        (40, 40),
        (40, 171),
        (171, 40),
        (171, 171),
    ] {
        let mut g = scenario(P);
        for _ in 0..providers {
            put(&mut g, P, "Archetype of Aggression", Zone::Battlefield);
            put(&mut g, P, "Archetype of Finality", Zone::Battlefield);
        }
        let mut recipients = Vec::new();
        for _ in 0..width {
            let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            let foe = put(&mut g, Q, "Typhoid Rats", Zone::Battlefield);
            recipients.push((own, foe));
        }
        let budget = 200 * g.state.objects.len();
        for attacking in [false, true] {
            if attacking {
                for &(card, _) in &recipients {
                    g.state.attackers.push(Attacker {
                        card,
                        defender: Some(CombatDefender::Player(Q)),
                        blocked: false,
                    });
                }
            }
            Game::limit_next_legality_check(budget);
            let layers = g
                .check_work(|| ability_evaluation::evaluate_abilities(&g))
                .expect("full layer evaluation must stay linear");
            for &(own, foe) in &recipients {
                assert!(layers.result.objects[own as usize].keywords.contains(both));
                assert!(
                    !layers.result.objects[foe as usize]
                        .keywords
                        .intersects(both)
                );
            }
            Game::limit_next_legality_check(budget);
            g.check_work(|| {
                let query = g.characteristic_query();
                for &(own, foe) in &recipients {
                    assert!(query.keywords(own).contains(both));
                    assert!(!query.keywords(foe).intersects(both));
                }
            })
            .expect("independent characteristic query must stay linear");
        }
        g.state.attackers.clear();
        let (own, _) = recipients[0];
        g.change_controller(g.object_ref(own), Q);
        assert!(!g.keywords(own).intersects(both));
    }
}

#[test]
fn grisly_transformation_grants_a_hostile_bearer_intimidate_and_draws_for_the_aura_controller() {
    let mut g = scenario(P);
    let bearer = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let red = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let green = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut g, P, "Ornithopter", Zone::Battlefield);
    let top = g.top_library_card(P).unwrap();
    let aura = play(&mut g, "Grisly Transformation", Some(bearer));
    let mut illegal = g.clone();
    illegal.move_object(bearer, Zone::Hand);
    settle(&mut illegal);
    assert_eq!(illegal.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(illegal.top_library_card(P), Some(top));

    passes(&mut g);
    let grantor = g.object_ref(aura);
    let granted = |game: &Game| {
        game.object_view(bearer).static_grant_available(
            grantor,
            Card::from_name("Grisly Transformation").unwrap(),
            GrantedStaticRule::Intimidate,
        )
    };
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(bearer)));
    assert!(granted(&g));
    assert_eq!(g.top_library_card(P), Some(top));
    for removed in [false, true] {
        let mut line = g.clone();
        if removed {
            play(&mut line, "Disenchant", Some(aura));
            passes(&mut line);
            assert_eq!(line.object_view(aura).zone, Zone::Graveyard);
            assert!(!granted(&line));
            assert_eq!(line.top_library_card(P), Some(top));
        }
        settle(&mut line);
        assert_eq!(line.object_view(top).zone, Zone::Hand);
        assert_eq!(line.state.players[P.index()].cards_drawn_this_turn, 1);
        assert_eq!(line.state.players[Q.index()].cards_drawn_this_turn, 0);
        expire(&mut line);
        attack(&mut line, &[bearer]);
        passes(&mut line);
        assert_eq!(granted(&line), !removed);
        if removed {
            branch(&mut line, block(red, bearer));
        } else {
            reject(&mut line, block(red, bearer));
            branch(&mut line.clone(), block(green, bearer));
            branch(&mut line, block(artifact, bearer));
        }
    }
}
