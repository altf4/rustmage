//! Khans of Tarkir. Black, red and Mardu cards interact through paid choices and actual combat.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const BLACK: Mana = [0, 0, 1, 0, 0, 0];

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn play(g: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let caster = g.actor().unwrap();
    let card = put(g, caster, name, Zone::Hand);
    cast(g, card, target);
    card
}

fn resolve(g: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = play(g, name, target);
    settle(g);
    card
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn order(g: &mut Game) {
    for _ in 0..12 {
        if !matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    panic!("unexpected number of simultaneous triggers");
}

fn attack(g: &mut Game, attackers: &[CardId]) {
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    passes(g);
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

fn through_combat(g: &mut Game, step: Step) {
    for _ in 0..12 {
        if g.state.step == step {
            return;
        }
        choose(g, |a| matches!(a, Action::Pass | Action::FinishBlockers));
    }
    panic!("did not reach {step:?}");
}

fn morph(g: &mut Game, name: &str) -> ObjectRef {
    let card = put(g, P, name, Zone::Hand);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 3];
    act(g, Action::AnnounceMorph { card });
    pay(g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(g.observe(Q).face_down_spells[0].underlying, None);
    settle(g);
    let row = *g.observe(Q).face_down_permanents.last().unwrap();
    assert_eq!(row.underlying, None);
    assert_eq!(row.cause, FaceDownCause::Morph);
    let hidden = g.object_view(row.object.card);
    assert_eq!(
        (hidden.name, hidden.colors, hidden.keywords),
        ("", 0, Keywords::NONE)
    );
    assert_eq!(stats(g, row.object.card), (2, 2));
    row.object
}

fn flip(g: &mut Game, object: ObjectRef, generic: u32, symbols: &[ChoiceColor]) {
    let cost = ManaCost::with_symbols(generic, symbols);
    let mut payment = [0, 0, 0, 0, 0, generic];
    for color in symbols {
        payment[color.index()] += 1;
    }
    g.state.players[P.index()].mana = payment;
    act(g, Action::BeginMorphFaceUp { object, cost });
    act(g, Action::PayFaceUp { payment });
    assert_eq!(g.object_ref(object.card), object);
    assert!(!g.is_face_down(object));
    assert_eq!(g.counter_count(object.card, CounterKind::PlusOne), 0);
}

#[test]
fn ordinary_morphs_restore_the_printed_body_in_place_without_a_counter() {
    for (name, generic, color, size, keywords) in [
        (
            "Ainok Tracker",
            4,
            ChoiceColor::Red,
            (3, 3),
            Keywords::FIRST_STRIKE,
        ),
        (
            "Canyon Lurkers",
            3,
            ChoiceColor::Red,
            (5, 2),
            Keywords::NONE,
        ),
        (
            "Krumar Bond-Kin",
            4,
            ChoiceColor::Black,
            (5, 3),
            Keywords::NONE,
        ),
        (
            "Sidisi's Pet",
            1,
            ChoiceColor::Black,
            (1, 4),
            Keywords::LIFELINK,
        ),
        (
            "Grim Haruspex",
            0,
            ChoiceColor::Black,
            (3, 2),
            Keywords::NONE,
        ),
    ] {
        let mut g = scenario(P);
        let object = morph(&mut g, name);
        let cost = ManaCost::with_symbols(generic, &[color]);
        g.state.players[P.index()].mana = [0, 0, 0, 0, 0, generic + 1];
        reject(&mut g, Action::BeginMorphFaceUp { object, cost });
        flip(&mut g, object, generic, &[color]);
        assert_eq!(g.object_view(object.card).name, name);
        assert_eq!(stats(&g, object.card), size, "{name}");
        assert_eq!(g.keywords(object.card), keywords, "{name}");
    }
}

#[test]
fn stolen_ashcloud_returns_to_the_thief_and_burns_both_players_only_on_turn_up() {
    let mut g = scenario(P);
    let phoenix = put(&mut g, Q, "Ashcloud Phoenix", Zone::Battlefield);
    let target = Some(Target::Card(phoenix));
    resolve(&mut g, "Act of Treason", target);
    assert_eq!(g.object_view(phoenix).controller, P);
    play(&mut g, "Shock", target);
    passes(&mut g);
    assert_eq!(g.object_view(phoenix).zone, Zone::Graveyard);
    assert_eq!(g.state.stack[0].controller, P);
    let mut stale = g.clone();
    stale.move_object(phoenix, Zone::Exile);
    stale.move_object(phoenix, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(phoenix).zone, Zone::Graveyard);

    settle(&mut g);
    let returned = g.observe(Q).face_down_permanents[0];
    assert_eq!(returned.underlying, Card::from_name("Ashcloud Phoenix"));
    let body = g.object_view(returned.object.card);
    assert_eq!((body.owner, body.controller), (Q, P));
    assert_eq!(
        (body.power, body.toughness, body.keywords),
        (2, 2, Keywords::NONE)
    );
    let mut down = g.clone();
    resolve(&mut down, "Shock", Some(Target::Card(body.id)));
    assert!(down.observe(P).face_down_permanents.is_empty());
    assert!(!down.on_battlefield(body.id));

    flip(&mut g, returned.object, 4, &[ChoiceColor::Red; 2]);
    assert_eq!(stats(&g, body.id), (4, 1));
    assert_eq!(g.keywords(body.id), Keywords::FLYING);
    settle(&mut g);
    assert_eq!([g.state.players[0].life, g.state.players[1].life], [18, 18]);
    g.finish_cleanup();
    assert_eq!(g.object_view(body.id).controller, P);
}

#[test]
fn a_face_up_haruspex_counts_only_other_friendly_nontokens_in_the_same_sweep() {
    for face_up in [false, true] {
        let mut g = scenario(P);
        let host = morph(&mut g, "Grim Haruspex");
        if face_up {
            flip(&mut g, host, 0, &[ChoiceColor::Black]);
        }
        put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        put(&mut g, P, "Hill Giant", Zone::Battlefield);
        put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        g.create_tokens(P, Card::from_catalogue_id(5324), 1, false);
        g.state.players[P.index()].mana = [2, 0, 0, 0, 0, 2];
        play(&mut g, "Day of Judgment", None);
        passes(&mut g);
        order(&mut g);
        let expected = if face_up { 2 } else { 0 };
        assert_eq!(g.state.stack.len(), expected);
        settle(&mut g);
        assert_eq!(g.hand_count(P), expected);
    }
}

#[test]
fn instigator_takes_another_creature_only_during_its_controllers_turn() {
    let mut g = scenario(P);
    let host = morph(&mut g, "Jeering Instigator");
    let victim = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.state.objects[victim as usize].tapped = true;
    let mut off_turn = g.clone();
    off_turn.state.active = Q;
    flip(&mut off_turn, host, 2, &[ChoiceColor::Red]);
    assert_eq!(off_turn.state.pending, Pending::Priority);
    assert!(off_turn.state.stack.is_empty());
    flip(&mut g, host, 2, &[ChoiceColor::Red]);
    reject(&mut g, target(host.card));
    act(&mut g, target(victim));
    let mut stale = g.clone();
    stale.move_object(victim, Zone::Exile);
    stale.move_object(victim, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(victim).controller, Q);
    settle(&mut g);
    assert_eq!(g.object_view(victim).controller, P);
    assert!(!g.object_view(victim).tapped);
    assert!(g.keywords(victim).contains(Keywords::HASTE));
    g.finish_cleanup();
    assert_eq!(g.object_view(victim).controller, Q);
    assert!(!g.keywords(victim).contains(Keywords::HASTE));
}

#[test]
fn reveal_morphs_show_only_the_paid_card_and_then_choose_their_distinct_targets() {
    for (name, wrong) in [("Ruthless Ripper", "Shock"), ("Horde Ambusher", "Duress")] {
        let mut g = scenario(P);
        let host = morph(&mut g, name);
        let witness = put(&mut g, P, "Crackling Doom", Zone::Hand);
        let invalid = put(&mut g, P, wrong, Zone::Hand);
        let attacker = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let action = |reveal| Action::TurnFaceUpRevealing {
            object: host,
            reveal,
        };
        let bad = action(g.object_ref(invalid));
        reject(&mut g, bad);
        let reveal = g.object_ref(witness);
        assert!(g.observe(Q).known_hand.is_empty());
        let saved = g.snapshot();
        let index = g
            .legal_actions()
            .iter()
            .position(|a| *a == action(reveal))
            .unwrap();
        let mut indexed = g.clone();
        indexed.apply_index(P, indexed.revision(), index).unwrap();
        act(&mut g, action(reveal));
        assert_eq!(g.snapshot(), indexed.snapshot());
        indexed.restore(&saved).unwrap();
        assert_eq!(indexed.snapshot(), saved);
        assert!(indexed.observe(Q).known_hand.is_empty());
        assert_eq!(g.object_view(witness).zone, Zone::Hand);
        assert_eq!(g.observe(Q).known_hand, [reveal]);
        if name == "Ruthless Ripper" {
            assert_eq!(stats(&g, host.card), (1, 1));
            assert_eq!(g.keywords(host.card), Keywords::DEATHTOUCH);
            reject(&mut g, target(blocker));
            for player in [P, Q] {
                let mut branch = g.clone();
                act(
                    &mut branch,
                    Action::ChooseTarget {
                        target: Target::Player(player),
                    },
                );
                settle(&mut branch);
                assert_eq!(branch.state.players[player.index()].life, 18);
                assert_eq!(branch.state.players[player.other().index()].life, 20);
            }
        } else {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(Q),
                },
            );
            act(&mut g, target(blocker));
            settle(&mut g);
            attack(&mut g, &[attacker]);
            passes(&mut g);
            reject(&mut g, Action::Block { blocker, attacker });
        }
    }
}

#[test]
fn ambusher_damages_its_controller_for_blocking_only_when_already_face_up() {
    for face_up in [false, true] {
        let mut g = scenario(P);
        let blocker = if face_up {
            put(&mut g, Q, "Horde Ambusher", Zone::Battlefield)
        } else {
            let host = morph(&mut g, "Horde Ambusher");
            g.change_controller(host, Q);
            host.card
        };
        let attacker = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        attack(&mut g, &[attacker]);
        passes(&mut g);
        act(&mut g, Action::Block { blocker, attacker });
        act(&mut g, Action::FinishBlockers);
        settle(&mut g);
        assert_eq!(
            g.state.players[Q.index()].life,
            if face_up { 19 } else { 20 }
        );
        assert_eq!(g.state.players[P.index()].life, 20);
    }
}

fn lose_an_attacker(g: &mut Game) {
    let attacker = put(g, P, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(g, Q, "Hill Giant", Zone::Battlefield);
    attack(g, &[attacker]);
    passes(g);
    act(g, Action::Block { blocker, attacker });
    act(g, Action::FinishBlockers);
    through_combat(g, Step::Main2);
    assert_eq!(g.object_view(attacker).zone, Zone::Graveyard);
    g.state.players[P.index()].mana = [8; 6];
}

fn after_attack() -> Game {
    let mut g = scenario(P);
    lose_an_attacker(&mut g);
    g
}

#[test]
fn raid_remembers_a_dead_attacker_for_entry_counters_trigger_conditions_and_life_loss() {
    for raid in [false, true] {
        let mut g = if raid { after_attack() } else { scenario(P) };
        let brute = play(&mut g, "Bellowing Saddlebrute", None);
        passes(&mut g);
        assert_eq!(stats(&g, brute), (4, 5));
        assert_eq!(
            g.state.stack.len(),
            1,
            "the unless clause is checked on resolution"
        );
        settle(&mut g);
        assert_eq!(g.state.players[0].life, if raid { 20 } else { 16 });

        let aspirant = resolve(&mut g, "War-Name Aspirant", None);
        assert_eq!(
            g.counter_count(aspirant, CounterKind::PlusOne),
            u64::from(raid)
        );
        assert_eq!(stats(&g, aspirant), if raid { (3, 2) } else { (2, 1) });
        let archer = play(&mut g, "Mardu Heart-Piercer", None);
        passes(&mut g);
        if raid {
            let mut body = g.clone();
            act(&mut body, target(brute));
            settle(&mut body);
            assert_eq!(body.object_view(brute).damage, 2);
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(Q),
                },
            );
        } else {
            assert!(g.state.stack.is_empty());
        }
        settle(&mut g);
        assert_eq!(stats(&g, archer), (2, 3));
        assert_eq!(g.state.players[1].life, if raid { 18 } else { 20 });
    }
}

#[test]
fn champion_cannot_block_and_only_returns_from_its_exact_graveyard_incarnation_after_raid() {
    let name = "Bloodsoaked Champion";
    let mut idle = scenario(P);
    let card = put(&mut idle, P, name, Zone::Graveyard);
    reject(&mut idle, activate(card, 0));
    let attacker = put(&mut idle, P, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut idle, Q, name, Zone::Battlefield);
    attack(&mut idle, &[attacker]);
    passes(&mut idle);
    reject(&mut idle, Action::Block { blocker, attacker });

    let mut g = after_attack();
    let champion = put(&mut g, P, name, Zone::Graveyard);
    g.state.players[0].mana = BLACK;
    reject(&mut g, activate(champion, 0));
    g.state.players[0].mana[5] = 1;
    act(&mut g, activate(champion, 0));
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let mut stale = g.clone();
    stale.move_object(champion, Zone::Exile);
    stale.move_object(champion, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(champion).zone, Zone::Graveyard);
    settle(&mut g);
    assert!(g.on_battlefield(champion));
    assert!(!g.object_view(champion).tapped);
    assert_eq!(stats(&g, champion), (2, 1));
}

#[test]
fn aspirant_checks_blocker_power_and_swiftwing_flies_and_strikes_before_regular_damage() {
    let mut g = scenario(P);
    let warrior = put(&mut g, P, "War-Name Aspirant", Zone::Battlefield);
    let guard = put(&mut g, Q, "Llanowar Elves", Zone::Battlefield);
    let flyer = put(&mut g, Q, "Healer's Hawk", Zone::Battlefield);
    let bat = resolve(&mut g, "Gurmag Swiftwing", None);
    assert_eq!(stats(&g, bat), (1, 2));
    assert_eq!(
        g.keywords(bat),
        Keywords::FLYING
            .union(Keywords::FIRST_STRIKE)
            .union(Keywords::HASTE)
    );
    attack(&mut g, &[warrior, bat]);
    passes(&mut g);
    let block = |attacker| Action::Block {
        blocker: guard,
        attacker,
    };
    reject(&mut g, block(warrior));
    g.add_counter(guard, CounterKind::PlusOne, 1);
    reject(&mut g, block(bat));
    act(&mut g, block(warrior));
    act(
        &mut g,
        Action::Block {
            blocker: flyer,
            attacker: bat,
        },
    );
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.state.step, Step::FirstStrikeDamage);
    assert_eq!(g.object_view(flyer).zone, Zone::Graveyard);
    assert!(g.on_battlefield(guard));
    passes(&mut g);
    assert_eq!(g.object_view(bat).damage, 0);
    assert_eq!(g.state.players[1].life, 20);
}

#[test]
fn blazebringer_is_sacrificed_only_at_end_of_combat_after_attacking_or_blocking() {
    for blocking in [false, true] {
        let mut g = scenario(P);
        let body = put(
            &mut g,
            if blocking { Q } else { P },
            "Mardu Blazebringer",
            Zone::Battlefield,
        );
        if blocking {
            let attacker = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
            attack(&mut g, &[attacker]);
            passes(&mut g);
            act(
                &mut g,
                Action::Block {
                    blocker: body,
                    attacker,
                },
            );
            act(&mut g, Action::FinishBlockers);
        } else {
            attack(&mut g, &[body]);
        }
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
        through_combat(&mut g, Step::EndCombat);
        assert!(g.on_battlefield(body));
        assert_eq!(g.state.stack.len(), 1);
        let mut blink = g.clone();
        blink.move_object(body, Zone::Exile);
        blink.move_object(body, Zone::Battlefield);
        settle(&mut blink);
        assert!(blink.on_battlefield(body));
        settle(&mut g);
        assert_eq!(g.object_view(body).zone, Zone::Graveyard);
    }
}

#[test]
fn spoils_buffs_the_whole_team_but_offers_one_life_payment_per_connecting_warrior() {
    let mut g = scenario(P);
    let spoils = put(&mut g, P, "Raiders' Spoils", Zone::Battlefield);
    let first = put(&mut g, P, "War-Name Aspirant", Zone::Battlefield);
    let second = put(&mut g, P, "Bloodsoaked Champion", Zone::Battlefield);
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bloodsoaked Champion", Zone::Battlefield);
    assert_eq!(stats(&g, first), (3, 1));
    assert_eq!(stats(&g, second), (3, 1));
    assert_eq!(stats(&g, bear), (3, 2));
    assert_eq!(stats(&g, enemy), (2, 1));
    attack(&mut g, &[first, second, bear]);
    through_combat(&mut g, Step::CombatDamage);
    order(&mut g);
    assert_eq!(g.state.players[1].life, 11);
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    act(&mut g, Action::DeclineResolutionLife);
    assert_eq!(g.hand_count(P), 0);
    passes(&mut g);
    act(&mut g, Action::PayResolutionLife);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 19);
    assert_eq!(g.hand_count(P), 1);
    g.move_object(spoils, Zone::Graveyard);
    assert_eq!(stats(&g, first), (2, 1));
    assert_eq!(stats(&g, bear), (2, 2));
}

#[test]
fn twins_gain_prowess_from_a_noncreature_before_both_damage_steps() {
    let mut g = scenario(P);
    let twins = put(&mut g, P, "Dragon-Style Twins", Zone::Battlefield);
    resolve(&mut g, "Bear Cub", None);
    assert_eq!(stats(&g, twins), (3, 3));
    assert_eq!(g.keywords(twins), Keywords::DOUBLE_STRIKE);
    play(&mut g, "Hordeling Outburst", None);
    passes(&mut g);
    assert_eq!(stats(&g, twins), (4, 4));
    assert_eq!(g.controlled_token_ids(P).count(), 0);
    settle(&mut g);
    attack(&mut g, &[twins]);
    through_combat(&mut g, Step::FirstStrikeDamage);
    assert_eq!(g.state.players[1].life, 16);
    passes(&mut g);
    assert_eq!(g.state.players[1].life, 12);
    g.finish_cleanup();
    assert_eq!(stats(&g, twins), (3, 3));
}

#[test]
fn goblinslide_optional_payment_makes_a_hasty_goblin_before_the_three_ordinary_ones() {
    let mut g = scenario(P);
    put(&mut g, P, "Goblinslide", Zone::Battlefield);
    resolve(&mut g, "Bear Cub", None);
    assert_eq!(g.controlled_token_ids(P).count(), 0);
    g.state.players[0].mana = [0, 0, 0, 2, 0, 2];
    play(&mut g, "Hordeling Outburst", None);
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.controlled_token_ids(P).count(), 3);
    act(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let hasty = g.controlled_token_ids(P).next().unwrap();
    assert_eq!(g.controlled_token_ids(P).count(), 1);
    assert_eq!(g.object_view(hasty).card, Card::from_catalogue_id(19314));
    assert_eq!(g.keywords(hasty), Keywords::HASTE);
    settle(&mut g);
    let all: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(all.len(), 4);
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    passes(&mut g);
    for card in all {
        assert_eq!(stats(&g, card), (1, 1));
        assert_eq!(g.object_view(card).colors, colors::RED);
        assert!(g.has_subtype(card, "Goblin"));
        if card != hasty {
            assert_eq!(g.keywords(card), Keywords::NONE);
            reject(&mut g, Action::Attack { card });
        }
    }
    act(&mut g, Action::Attack { card: hasty });
}

fn cast_with_delve(
    g: &mut Game,
    name: &str,
    black: u32,
    count: usize,
    victim: Option<Target>,
) -> CardId {
    let card = put(g, P, name, Zone::Hand);
    let fuel: Vec<_> = (0..count)
        .map(|_| put(g, P, "Island", Zone::Graveyard))
        .collect();
    g.state.players[0].mana = [0, 0, black - 1, 0, 0, 1];
    reject(g, Action::AnnounceCast { card });
    g.state.players[0].mana = [0, 0, black, 0, 0, 0];
    act(g, Action::AnnounceCast { card });
    if name == "Empty the Pits" {
        reject(g, Action::ChooseX { value: 3 });
        act(g, Action::ChooseX { value: 2 });
    }
    if let Some(target) = victim {
        act(g, Action::ChooseTarget { target });
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    act(g, Action::BeginDelve);
    act(g, Action::ChooseCastCost { clause: 0 });
    for &id in &fuel {
        let object = g.object_ref(id);
        act(g, Action::ChooseDelver { object });
    }
    pay(g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(fuel.iter().all(|&id| g.object_view(id).zone == Zone::Exile));
    card
}

#[test]
fn empty_the_pits_requires_four_black_and_delves_twice_the_number_of_tapped_zombies() {
    let mut g = scenario(P);
    cast_with_delve(&mut g, "Empty the Pits", 4, 4, None);
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(P).count(), 2);
    for zombie in g.controlled_token_ids(P) {
        assert_eq!(stats(&g, zombie), (2, 2));
        assert_eq!(g.object_view(zombie).colors, colors::BLACK);
        assert!(g.object_view(zombie).tapped);
        assert!(g.has_subtype(zombie, "Zombie"));
    }
}

#[test]
fn murderous_cut_destroys_only_the_bound_creature_while_dead_drop_lets_the_player_choose_two() {
    let mut g = scenario(P);
    let victim = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    cast_with_delve(&mut g, "Murderous Cut", 1, 4, Some(Target::Card(victim)));
    let mut stale = g.clone();
    stale.move_object(victim, Zone::Exile);
    stale.move_object(victim, Zone::Battlefield);
    settle(&mut stale);
    assert!(stale.on_battlefield(victim));
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);

    for player in [P, Q] {
        let mut g = scenario(P);
        let first = put(&mut g, player, "Hill Giant", Zone::Battlefield);
        let second = put(&mut g, player, "Bear Cub", Zone::Battlefield);
        let saved = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
        let foreign = put(&mut g, player.other(), "Grizzly Bears", Zone::Battlefield);
        cast_with_delve(&mut g, "Dead Drop", 1, 9, Some(Target::Player(player)));
        passes(&mut g);
        assert_eq!(g.actor(), Some(player));
        let wrong = Action::Sacrifice {
            object: g.object_ref(foreign),
        };
        reject(&mut g, wrong);
        for id in [second, first] {
            let object = g.object_ref(id);
            act(&mut g, Action::Sacrifice { object });
        }
        settle(&mut g);
        assert!(g.on_battlefield(saved));
        assert!(g.on_battlefield(foreign));
        assert_eq!(g.object_view(first).zone, Zone::Graveyard);
        assert_eq!(g.object_view(second).zone, Zone::Graveyard);
    }
}

fn choose_clause(g: &mut Game, kind: CastCostClause) {
    let costs = g
        .state
        .announcing
        .as_ref()
        .unwrap()
        .cast_costs
        .as_ref()
        .unwrap();
    let clause = costs
        .clauses
        .iter()
        .position(|c| !c.paid && c.clause == kind)
        .unwrap() as u16;
    act(g, Action::ChooseCastCost { clause });
}

fn choose_x_target(g: &mut Game, value: u32, card: CardId) {
    act(g, Action::ChooseX { value });
    act(g, target(card));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

#[test]
fn necropolis_fiend_delves_to_enter_then_spends_new_fuel_mana_and_a_tap_to_shrink() {
    let mut g = scenario(P);
    let fiend = cast_with_delve(&mut g, "Necropolis Fiend", 2, 7, None);
    settle(&mut g);
    assert_eq!(g.keywords(fiend), Keywords::FLYING);
    assert_eq!(stats(&g, fiend), (4, 5));
    let victim = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let fuel = ["Grizzly Bears", "Forest"].map(|name| put(&mut g, P, name, Zone::Graveyard));
    g.state.players[0].mana[5] = 2;
    reject(&mut g, activate(fiend, 0));
    g.state.objects[fiend as usize].summoning_sick = false;
    act(&mut g, activate(fiend, 0));
    reject(&mut g, Action::ChooseX { value: 3 });
    let mut zero = g.clone();
    choose_x_target(&mut zero, 0, victim);
    pay(&mut zero);
    settle(&mut zero);
    assert!(zero.object_view(fiend).tapped);
    assert_eq!(stats(&zero, victim), (3, 3));
    choose_x_target(&mut g, 2, victim);
    act(&mut g, Action::BeginOrderedCosts);
    choose_clause(&mut g, CastCostClause::Additional);
    for id in fuel {
        let object = g.object_ref(id);
        act(&mut g, Action::ChooseAdditionalCost { object });
    }
    choose_clause(&mut g, CastCostClause::Mana);
    pay(&mut g);
    assert!(g.object_view(fiend).tapped);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(fuel.iter().all(|&id| g.object_view(id).zone == Zone::Exile));
    assert_eq!(stats(&g, victim), (3, 3));
    settle(&mut g);
    assert_eq!(stats(&g, victim), (1, 1));
    g.finish_cleanup();
    assert_eq!(stats(&g, victim), (3, 3));
}

#[test]
fn outlast_requires_sorcery_timing_and_retribution_spends_the_deathtouch_counters() {
    let mut g = scenario(P);
    let lord = put(&mut g, P, "Mer-Ek Nightblade", Zone::Battlefield);
    let ancestor = put(&mut g, P, "Disowned Ancestor", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
    g.add_counter(enemy, CounterKind::PlusOne, 1);
    assert_eq!(stats(&g, ancestor), (0, 4));
    assert_eq!(stats(&g, lord), (2, 3));
    for (source, generic) in [(lord, 0), (ancestor, 1)] {
        assert!(!g.keywords(source).contains(Keywords::DEATHTOUCH));
        g.state.players[0].mana = [0, 0, 1, 0, 0, generic];
        g.state.step = Step::Upkeep;
        reject(&mut g, activate(source, 0));
        g.state.step = Step::Main1;
        g.state.objects[source as usize].summoning_sick = true;
        reject(&mut g, activate(source, 0));
        g.state.objects[source as usize].summoning_sick = false;
        act(&mut g, activate(source, 0));
        pay(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert!(g.object_view(source).tapped);
        assert_eq!(g.counter_count(source, CounterKind::PlusOne), 0);
        settle(&mut g);
        assert_eq!(g.counter_count(source, CounterKind::PlusOne), 1);
        assert!(g.keywords(source).contains(Keywords::DEATHTOUCH));
        assert!(!g.keywords(enemy).contains(Keywords::DEATHTOUCH));
    }
    assert_eq!(stats(&g, ancestor), (1, 5));
    g.add_counter(ancestor, CounterKind::PlusOne, 1);
    let removal = put(&mut g, P, "Retribution of the Ancients", Zone::Battlefield);
    g.state.players[0].mana = BLACK;
    act(&mut g, activate(removal, 0));
    reject(&mut g, Action::ChooseX { value: 4 });
    choose_x_target(&mut g, 3, enemy);
    pay(&mut g);
    choose_clause(&mut g, CastCostClause::Additional);
    let spend = |object| Action::ChooseCreatureCounterCost {
        object,
        counter: CounterKind::PlusOne,
    };
    let illegal = spend(g.object_ref(enemy));
    reject(&mut g, illegal);
    for id in [ancestor, ancestor, lord] {
        let object = g.object_ref(id);
        act(&mut g, spend(object));
    }
    assert_eq!(g.state.players[0].mana, [0; 6]);
    for id in [ancestor, lord] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 0);
        assert!(!g.keywords(id).contains(Keywords::DEATHTOUCH));
    }
    assert_eq!(stats(&g, enemy), (6, 6));
    settle(&mut g);
    assert_eq!(stats(&g, enemy), (3, 3));
    g.finish_cleanup();
    assert_eq!(stats(&g, enemy), (6, 6));
}

fn sacrifice_another(g: &mut Game, card: CardId, fodder: CardId) {
    act(g, activate(card, 0));
    let invalid = Action::ChooseAdditionalCost {
        object: g.object_ref(card),
    };
    reject(g, invalid);
    let object = g.object_ref(fodder);
    act(g, Action::ChooseAdditionalCost { object });
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    assert_eq!(g.object_view(fodder).zone, Zone::Graveyard);
}

#[test]
fn butcher_sacrifices_another_before_choosing_each_keyword_at_resolution() {
    let mut g = scenario(P);
    let butcher = put(&mut g, P, "Butcher of the Horde", Zone::Battlefield);
    assert_eq!(stats(&g, butcher), (5, 4));
    assert_eq!(g.keywords(butcher), Keywords::FLYING);
    reject(&mut g, activate(butcher, 0));
    let mut gained = Keywords::FLYING;
    for (index, ability) in [
        (0, Keywords::VIGILANCE),
        (1, Keywords::LIFELINK),
        (2, Keywords::HASTE),
    ] {
        let fodder = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        sacrifice_another(&mut g, butcher, fodder);
        assert_eq!(g.keywords(butcher), gained);
        passes(&mut g);
        act(&mut g, Action::ChooseKeyword { index });
        settle(&mut g);
        gained = gained.union(ability);
        assert_eq!(g.keywords(butcher), gained);
    }
    g.finish_cleanup();
    assert_eq!(g.keywords(butcher), Keywords::FLYING);
}

#[test]
fn bloodsucker_drains_for_four_toughness_and_counts_itself_in_a_sweep() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Kheru Bloodsucker", Zone::Battlefield);
    reject(&mut g, activate(source, 0));
    for (bodies, life) in [(0, 20), (1, 22)] {
        let victim = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        if bodies == 1 {
            g.add_counter(victim, CounterKind::PlusOne, 1);
        }
        g.state.players[0].mana = [0, 0, 1, 0, 0, 2];
        sacrifice_another(&mut g, source, victim);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert_eq!(g.counter_count(source, CounterKind::PlusOne), bodies);
        settle(&mut g);
        assert_eq!(g.counter_count(source, CounterKind::PlusOne), bodies + 1);
        assert_eq!(g.state.players[0].life, life);
        assert_eq!(g.state.players[1].life, 40 - life);
    }
    assert_eq!(stats(&g, source), (4, 4));
    put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
    g.state.players[0].mana = [2, 0, 0, 0, 0, 2];
    resolve(&mut g, "Day of Judgment", None);
    assert_eq!(g.state.players[0].life, 24);
    assert_eq!(g.state.players[1].life, 16);
}

#[test]
fn despise_reveals_every_card_but_only_the_caster_can_choose_a_creature_or_walker() {
    let mut g = scenario(Q);
    let creature = put(&mut g, P, "Ornithopter", Zone::Hand);
    let walker = put(&mut g, P, "Sarkhan, the Dragonspeaker", Zone::Hand);
    let land = put(&mut g, P, "Forest", Zone::Hand);
    let card = put(&mut g, Q, "Despise", Zone::Hand);
    assert!(!g.observe(Q).objects.iter().any(|o| o.id == walker));
    act(&mut g, Action::AnnounceCast { card });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    pay(&mut g);
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    for id in [land, walker, creature] {
        assert!(g.observe(Q).objects.iter().any(|o| o.id == id));
    }
    let invalid = Action::ChooseHandCard {
        object: Some(g.object_ref(land)),
    };
    reject(&mut g, invalid);
    reject(&mut g, Action::ChooseHandCard { object: None });
    for chosen in [walker, creature] {
        let mut branch = g.clone();
        act(
            &mut branch,
            Action::ChooseHandCard {
                object: Some(g.object_ref(chosen)),
            },
        );
        settle(&mut branch);
        assert_eq!(branch.object_view(chosen).zone, Zone::Graveyard);
        assert_eq!(branch.hand_count(P), 2);
    }
}

#[test]
fn crackling_doom_damages_before_the_opponent_breaks_a_greatest_power_tie() {
    let mut g = scenario(P);
    let first = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let second = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    g.add_counter(second, CounterKind::PlusOne, 1);
    let small = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let own = put(&mut g, P, "Shivan Dragon", Zone::Battlefield);
    play(&mut g, "Crackling Doom", None);
    assert!(g.state.stack[0].targets.is_empty());
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(g.state.players[0].life, 20);
    assert_eq!(g.state.players[1].life, 18);
    for id in [small, own] {
        let object = g.object_ref(id);
        reject(&mut g, Action::Sacrifice { object });
    }
    for (lost, saved) in [(first, second), (second, first)] {
        let mut branch = g.clone();
        act(
            &mut branch,
            Action::Sacrifice {
                object: g.object_ref(lost),
            },
        );
        settle(&mut branch);
        assert_eq!(branch.object_view(lost).zone, Zone::Graveyard);
        assert!(branch.on_battlefield(saved));
        assert!(branch.on_battlefield(own));
    }
}

#[test]
fn death_frenzy_shrinks_the_original_creatures_and_counts_later_token_deaths_too() {
    let mut g = scenario(P);
    let own = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let survivor = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    play(&mut g, "Death Frenzy", None);
    passes(&mut g);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    assert_eq!(g.object_view(own).zone, Zone::Graveyard);
    assert_eq!(g.object_view(foe).zone, Zone::Graveyard);
    assert_eq!(stats(&g, survivor), (1, 1));
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 22);
    g.create_tokens(Q, Card::from_catalogue_id(5324), 1, false);
    let late = g.controlled_token_ids(Q).next().unwrap();
    assert_eq!(stats(&g, late), (1, 1));
    resolve(&mut g, "Shock", Some(Target::Card(late)));
    assert_eq!(g.state.players[0].life, 23);
    g.finish_cleanup();
    assert_eq!(stats(&g, survivor), (3, 3));
    g.move_object(survivor, Zone::Graveyard);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    assert_eq!(g.state.players[0].life, 23);
}

#[test]
fn swarm_starts_with_two_counters_and_grows_for_each_other_death_on_either_side() {
    let mut g = scenario(P);
    let swarm = resolve(&mut g, "Swarm of Bloodflies", None);
    assert_eq!(g.counter_count(swarm, CounterKind::PlusOne), 2);
    assert_eq!(stats(&g, swarm), (2, 2));
    assert_eq!(g.keywords(swarm), Keywords::FLYING);
    let exiled = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    g.move_object(exiled, Zone::Exile);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    g.create_tokens(P, Card::from_catalogue_id(5324), 1, false);
    let token = g.controlled_token_ids(P).next().unwrap();
    resolve(&mut g, "Shock", Some(Target::Card(token)));
    assert_eq!(stats(&g, swarm), (3, 3));
    let enemy = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    resolve(&mut g, "Shock", Some(Target::Card(enemy)));
    assert_eq!(g.counter_count(swarm, CounterKind::PlusOne), 4);
    assert_eq!(stats(&g, swarm), (4, 4));
}

#[test]
fn bring_low_checks_the_live_counter_and_rite_creates_just_one_plain_snake() {
    for count in [0, 2] {
        let mut g = scenario(P);
        let victim = put(&mut g, Q, "Rotting Mastodon", Zone::Battlefield);
        let aimed = Some(Target::Card(victim));
        g.add_counter(victim, CounterKind::Storage, 1);
        play(&mut g, "Bring Low", aimed);
        if count != 0 {
            g.add_counter(victim, CounterKind::PlusOne, count);
        }
        settle(&mut g);
        assert_eq!(g.object_view(victim).damage, if count == 0 { 3 } else { 5 });
        play(&mut g, "Rite of the Serpent", aimed);
        let mut stale = g.clone();
        stale.move_object(victim, Zone::Exile);
        stale.move_object(victim, Zone::Battlefield);
        settle(&mut stale);
        assert!(stale.on_battlefield(victim));
        assert_eq!(stale.controlled_token_ids(P).count(), 0);
        settle(&mut g);
        assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
        assert_eq!(g.controlled_token_ids(P).count(), usize::from(count > 0));
        if count > 0 {
            let snake = g.controlled_token_ids(P).next().unwrap();
            assert_eq!(g.object_view(snake).card, Card::from_catalogue_id(19315));
            assert!(!g.object_view(snake).card.has_rules_abilities());
            assert_eq!(g.object_view(snake).colors, colors::GREEN);
            assert_eq!(stats(&g, snake), (1, 1));
            assert!(g.has_subtype(snake, "Snake"));
            assert_eq!(g.keywords(snake), Keywords::NONE);
        }
    }
}

#[test]
fn burn_away_exiles_the_current_graveyard_of_the_controller_at_death() {
    let mut g = scenario(P);
    let victim = put(&mut g, P, "Rotting Mastodon", Zone::Battlefield);
    let old = put(&mut g, Q, "Island", Zone::Graveyard);
    let target = Some(Target::Card(victim));
    resolve(&mut g, "Burn Away", target);
    assert_eq!(g.object_view(victim).damage, 6);
    assert_eq!(g.object_view(old).zone, Zone::Graveyard);
    g.record_control(g.object_ref(victim), Q, None);
    let mut later = g.clone();
    later.finish_cleanup();
    later.move_object(victim, Zone::Graveyard);
    later.prepare_triggers();
    assert!(later.state.stack.is_empty());
    assert_eq!(later.object_view(old).zone, Zone::Graveyard);
    play(&mut g, "Shock", target);
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.object_view(old).zone, Zone::Graveyard);
    let late = put(&mut g, Q, "Grizzly Bears", Zone::Graveyard);
    settle(&mut g);
    for card in [old, late] {
        assert_eq!(g.object_view(card).zone, Zone::Exile);
    }
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);

    let mut lethal = scenario(P);
    let bear = put(&mut lethal, Q, "Bear Cub", Zone::Battlefield);
    resolve(&mut lethal, "Burn Away", Some(Target::Card(bear)));
    assert_eq!(lethal.object_view(bear).zone, Zone::Exile);
}

#[test]
fn dragon_grip_uses_current_power_only_for_permission_and_follows_its_enchanted_creature() {
    let mut g = scenario(P);
    g.state.active = Q;
    g.state.step = Step::Upkeep;
    let enabling = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let host = put(&mut g, Q, "Summit Prowler", Zone::Battlefield);
    let card = put(&mut g, P, "Dragon Grip", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card });
    g.add_counter(enabling, CounterKind::PlusOne, 1);
    cast(&mut g, card, Some(Target::Card(host)));
    g.move_object(enabling, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(stats(&g, host), (6, 3));
    assert_eq!(g.keywords(host), Keywords::FIRST_STRIKE);
    g.move_object(card, Zone::Graveyard);
    assert_eq!(stats(&g, host), (4, 3));
    assert_eq!(g.keywords(host), Keywords::NONE);
}

#[test]
fn snakeskin_grants_regeneration_to_the_bearer_controller_and_saves_it_only_once() {
    let mut g = scenario(P);
    let body = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let aura = resolve(&mut g, "Molting Snakeskin", Some(Target::Card(body)));
    assert_eq!(stats(&g, body), (5, 3));
    let ability = Action::AnnounceAttachedAbility {
        grantor: g.object_ref(aura),
        ability: 0,
    };
    reject(&mut g, ability.clone());
    act(&mut g, Action::Pass);
    g.state.players[1].mana = [0, 0, 1, 0, 0, 2];
    act(&mut g, ability);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[1].mana, [0; 6]);
    let original = g.object_ref(body);
    let mut with_counter = g.clone();
    with_counter.add_counter(body, CounterKind::PlusOne, 1);
    resolve(
        &mut with_counter,
        "Rite of the Serpent",
        Some(Target::Card(body)),
    );
    assert!(with_counter.on_battlefield(body));
    assert_eq!(with_counter.controlled_token_ids(P).count(), 1);
    resolve(&mut g, "Bring Low", Some(Target::Card(body)));
    assert_eq!(g.object_ref(body), original);
    assert!(g.object_view(body).tapped);
    assert_eq!(g.object_view(body).damage, 0);
    resolve(&mut g, "Murder", Some(Target::Card(body)));
    assert_eq!(g.object_view(body).zone, Zone::Graveyard);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
}

fn claws(g: &mut Game, value: u32, target: Target) {
    let card = put(g, P, "Crater's Claws", Zone::Hand);
    act(g, Action::AnnounceCast { card });
    act(g, Action::ChooseX { value });
    act(g, Action::ChooseTarget { target });
    pay(g);
}

#[test]
fn claws_checks_ferocious_at_resolution_even_for_zero() {
    let mut g = scenario(P);
    let enabler = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let rival = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 0];
    claws(&mut g, 0, Target::Player(Q));
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let mut below = g.clone();
    settle(&mut below);
    assert_eq!(below.state.players[1].life, 20);
    g.add_counter(enabler, CounterKind::PlusOne, 1);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 2];
    claws(&mut g, 2, Target::Card(rival));
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let mut lost = g.clone();
    lost.move_object(enabler, Zone::Exile);
    settle(&mut lost);
    assert_eq!(lost.object_view(rival).damage, 2);
    settle(&mut g);
    assert_eq!(g.object_view(rival).damage, 4);
}

#[test]
fn howl_checks_raid_at_resolution_and_retargets_each_copy_of_only_the_next_spell() {
    for raid in [false, true] {
        let mut g = if raid { after_attack() } else { scenario(P) };
        resolve(&mut g, "Howl of the Horde", None);
        if !raid {
            // Attacking after Howl is too late to establish the second delayed trigger.
            lose_an_attacker(&mut g);
        }
        resolve(&mut g, "Bear Cub", None);
        let mut later = g.clone();
        later.finish_cleanup();
        act(&mut later, Action::Pass);
        later.state.players[0].mana[3] = 1;
        resolve(&mut later, "Shock", Some(Target::Player(Q)));
        assert_eq!(later.state.players[1].life, 18);
        let victim = put(&mut g, Q, "Rotting Mastodon", Zone::Battlefield);
        claws(&mut g, 2, Target::Player(Q));
        order(&mut g);
        let copies = if raid { 2 } else { 1 };
        assert_eq!(g.state.stack.len(), copies + 1);
        for target in [Target::Card(victim), Target::Player(P)]
            .into_iter()
            .take(copies)
        {
            passes(&mut g);
            act(&mut g, Action::SetStackTarget { index: 0, target });
            act(&mut g, Action::FinishStackTargets);
            let copy = g.state.stack.last().unwrap();
            assert!(copy.is_copy);
            assert_eq!(copy.x, Some(2));
            passes(&mut g);
        }
        settle(&mut g);
        assert_eq!(g.state.players[0].life, if raid { 18 } else { 20 });
        assert_eq!(g.state.players[1].life, 18);
        assert_eq!(g.object_view(victim).damage, 2);
        resolve(&mut g, "Shock", Some(Target::Player(Q)));
        assert_eq!(g.state.players[1].life, 16);
    }
}

#[test]
fn howl_can_keep_arc_lightnings_targets_and_fixed_division() {
    let mut g = scenario(P);
    resolve(&mut g, "Howl of the Horde", None);
    let big = put(&mut g, Q, "Rotting Mastodon", Zone::Battlefield);
    let small = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let card = put(&mut g, P, "Arc Lightning", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    act(&mut g, target(big));
    act(&mut g, target(small));
    act(&mut g, Action::FinishTargets);
    for amount in [2, 1] {
        act(&mut g, Action::AllocateTargetAmount { amount });
    }
    pay(&mut g);
    passes(&mut g);
    act(&mut g, Action::FinishStackTargets);
    settle(&mut g);
    assert_eq!(g.object_view(big).damage, 4);
    assert_eq!(g.object_view(small).damage, 2);
}

fn finish_loyalty(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    settle(g);
}

#[test]
fn sarkhan_can_hit_a_creature_or_attack_as_an_indestructible_dragon_without_losing_loyalty() {
    let mut g = scenario(P);
    let walker = resolve(&mut g, "Sarkhan, the Dragonspeaker", None);
    let victim = put(&mut g, Q, "Rotting Mastodon", Zone::Battlefield);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 4);
    reject(&mut g, activate(walker, 2));
    g.state.step = Step::Upkeep;
    reject(&mut g, activate(walker, 0));
    g.state.step = Step::Main1;
    let mut minus = g.clone();
    act(&mut minus, activate(walker, 1));
    reject(
        &mut minus,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    act(&mut minus, target(victim));
    finish_loyalty(&mut minus);
    assert_eq!(minus.object_view(victim).damage, 4);
    assert_eq!(minus.counter_count(walker, CounterKind::Loyalty), 1);
    reject(&mut minus, activate(walker, 0));

    act(&mut g, activate(walker, 0));
    finish_loyalty(&mut g);
    let body = g.object_view(walker);
    assert!(body.is_legendary() && body.has_subtype("Dragon"));
    assert!(!body.has_subtype("Sarkhan"));
    assert_eq!((body.kinds, body.colors), (CREATURE_KIND, colors::RED));
    assert_eq!((body.power, body.toughness), (4, 4));
    assert_eq!(
        body.keywords,
        Keywords::FLYING
            .union(Keywords::HASTE)
            .union(Keywords::INDESTRUCTIBLE)
    );
    for _ in 0..2 {
        resolve(&mut g, "Shock", Some(Target::Card(walker)));
    }
    assert_eq!(g.object_view(walker).damage, 4);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 5);
    attack(&mut g, &[walker]);
    through_combat(&mut g, Step::Main2);
    assert_eq!(g.state.players[1].life, 16);
    g.finish_cleanup();
    let original = g.object_view(walker);
    assert_eq!(original.kinds, PLANESWALKER_KIND);
    assert!(original.has_subtype("Sarkhan") && !original.has_subtype("Dragon"));
    assert_eq!(original.damage, 0);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 5);
}

#[test]
fn sarkhans_emblem_outlives_him_and_draws_two_extra_then_discards_only_on_its_owners_turn() {
    let mut g = scenario(P);
    let held = put(&mut g, P, "Mountain", Zone::Hand);
    let walker = resolve(&mut g, "Sarkhan, the Dragonspeaker", None);
    g.add_counter(walker, CounterKind::Loyalty, 2);
    act(&mut g, activate(walker, 2));
    finish_loyalty(&mut g);
    assert_eq!(g.object_view(walker).zone, Zone::Graveyard);
    for observer in [P, Q] {
        assert!(g.observe(observer).objects.iter().any(|row| {
            row.zone == Zone::Command
                && row.emblem.is_some()
                && row.card == Card::from_catalogue_id(19317)
        }));
    }
    let mut two = g.clone();
    let second = resolve(&mut two, "Sarkhan, the Dragonspeaker", None);
    two.add_counter(second, CounterKind::Loyalty, 2);
    act(&mut two, activate(second, 2));
    finish_loyalty(&mut two);
    two.begin_step(Step::Upkeep);
    passes(&mut two);
    two.prepare_triggers();
    order(&mut two);
    assert_eq!(two.state.stack.len(), 2);
    settle(&mut two);
    assert_eq!(two.state.players[0].cards_drawn_this_turn, 5);

    let mut opponent = g.clone();
    opponent.finish_cleanup();
    passes(&mut opponent);
    opponent.prepare_triggers();
    assert!(opponent.state.stack.is_empty());
    assert_eq!(opponent.hand_count(Q), 1);
    opponent.begin_step(Step::End);
    opponent.prepare_triggers();
    assert!(opponent.state.stack.is_empty());
    assert_eq!(opponent.hand_count(P), 1);

    g.begin_step(Step::Upkeep);
    passes(&mut g);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 3);
    assert_eq!(g.hand_count(P), 4);
    g.begin_step(Step::End);
    g.prepare_triggers();
    passes(&mut g);
    for _ in 0..4 {
        if !matches!(g.state.pending, Pending::EffectDiscard { .. }) {
            break;
        }
        choose(&mut g, |a| matches!(a, Action::Discard { .. }));
    }
    settle(&mut g);
    assert_eq!(g.hand_count(P), 0);
    assert_eq!(g.object_view(held).zone, Zone::Graveyard);
}
