//! Khans of Tarkir card interactions, including the Jeskai morph and combat cards.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const PLUS: CounterKind = CounterKind::PlusOne;
const W: ChoiceColor = ChoiceColor::White;
const U: ChoiceColor = ChoiceColor::Blue;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn play(g: &mut Game, name: &str) -> CardId {
    let card = put(g, P, name, Zone::Hand);
    cast(g, card, None);
    settle(g);
    card
}

fn ability(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn target(card: CardId) -> Action {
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

fn to_main_two(g: &mut Game) {
    for _ in 0..24 {
        if g.state.step == Step::Main2 {
            return;
        }
        if let Some(range) = g.damage_assignment_range() {
            act(
                g,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.maximum,
                },
            );
        } else if g.state.pending == Pending::Blockers {
            act(g, Action::FinishBlockers);
        } else {
            act(g, Action::Pass);
        }
    }
    panic!("expected second main");
}

fn next_upkeep(g: &mut Game) {
    g.state.step = Step::End;
    g.give_priority();
    passes(g);
    assert_eq!(g.state.step, Step::Upkeep);
}

fn check_warriors(g: &Game, count: usize) {
    let warriors: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(warriors.len(), count);
    for id in warriors {
        let token = g.object_view(id);
        assert!(token.has_subtype("Warrior"));
        assert_eq!(token.colors, colors::WHITE);
        assert_eq!(stats(g, id), (1, 1));
        assert_eq!(token.keywords, Keywords::NONE);
        assert!(!token.tapped);
    }
}

#[test]
fn white_outlast_requires_a_ready_source_sorcery_timing_and_each_printed_mana_cost() {
    for (name, generic, size, grant) in [
        ("Abzan Battle Priest", 0, (3, 2), Keywords::LIFELINK),
        ("Abzan Falconer", 0, (2, 3), Keywords::FLYING),
        ("Ainok Bond-Kin", 1, (2, 1), Keywords::FIRST_STRIKE),
        ("Salt Road Patrol", 1, (2, 5), Keywords::NONE),
        ("Herald of Anafenza", 2, (1, 2), Keywords::NONE),
    ] {
        let mut g = scenario(P);
        let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let rival = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let source = play(&mut g, name);
        assert_eq!(stats(&g, source), size, "{name}");
        assert_eq!(g.keywords(source), Keywords::NONE);
        reject(&mut g, ability(source));
        g.state.objects[source as usize].summoning_sick = false;
        g.state.step = Step::Upkeep;
        reject(&mut g, ability(source));
        g.state.step = Step::Main1;
        g.state.players[0].mana = [0, 0, 0, 0, 0, generic + 1];
        reject(&mut g, ability(source));
        if generic > 0 {
            g.state.players[0].mana = [1, 0, 0, 0, 0, generic - 1];
            reject(&mut g, ability(source));
        }
        g.state.players[0].mana = [1, 0, 0, 0, 0, generic];
        act(&mut g, ability(source));
        pay(&mut g);
        assert!(g.object_view(source).tapped);
        assert_eq!(g.counter_count(source, PLUS), 0);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        if name == "Herald of Anafenza" {
            assert_eq!(g.state.stack.len(), 2);
            let mut gone = g.clone();
            gone.move_object(source, Zone::Exile);
            settle(&mut gone);
            check_warriors(&gone, 1);
            passes(&mut g);
            check_warriors(&g, 1);
            assert_eq!(g.counter_count(source, PLUS), 0);
        }
        settle(&mut g);
        assert_eq!(stats(&g, source), (size.0 + 1, size.1 + 1), "{name}");
        assert_eq!(g.counter_count(source, PLUS), 1);
        assert_eq!(g.keywords(source), grant, "{name}");
        g.add_counter(ally, CounterKind::Lore, 1);
        assert_eq!(g.keywords(ally), Keywords::NONE);
        g.add_counter(ally, PLUS, 2);
        g.add_counter(rival, PLUS, 1);
        assert_eq!(g.keywords(ally), grant);
        assert_eq!(g.keywords(rival), Keywords::NONE);
        next_upkeep(&mut g);
        assert_eq!(g.keywords(ally), grant);
        g.set_counters(ally, Counters::default());
        assert_eq!(g.keywords(ally), Keywords::NONE);
        assert_eq!(g.keywords(source), grant);
    }
}

#[test]
fn sentinels_count_bearers_not_counters_and_exclude_themselves() {
    let mut g = scenario(P);
    let sentinels = play(&mut g, "High Sentinels of Arashin");
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    assert!(g.keywords(sentinels).contains(Keywords::FLYING));
    for (recipient, power) in [(enemy, 3), (sentinels, 4), (ally, 5), (ally, 5)] {
        g.state.players[0].mana = [1, 0, 0, 0, 0, 3];
        let before = g.counter_count(recipient, PLUS);
        act(&mut g, ability(sentinels));
        act(&mut g, target(recipient));
        pay(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        settle(&mut g);
        assert_eq!(g.counter_count(recipient, PLUS), before + 1);
        assert_eq!(stats(&g, sentinels), (power, power + 1));
    }
    g.record_control(g.object_ref(enemy), P, None);
    assert_eq!(stats(&g, sentinels), (6, 7));
    g.move_object(ally, Zone::Exile);
    assert_eq!(stats(&g, sentinels), (5, 6));
}

#[test]
fn brave_the_sands_and_counter_grants_change_real_block_and_damage_choices() {
    let mut g = scenario(Q);
    let blocker = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut g, P, "Ainok Bond-Kin", Zone::Battlefield);
    put(&mut g, P, "Abzan Battle Priest", Zone::Battlefield);
    let sands = put(&mut g, P, "Brave the Sands", Zone::Battlefield);
    let attackers = [(); 3].map(|_| put(&mut g, Q, "Savannah Lions", Zone::Battlefield));
    g.add_counter(blocker, PLUS, 1);
    assert!(
        g.keywords(blocker).contains(
            Keywords::FIRST_STRIKE
                .union(Keywords::LIFELINK)
                .union(Keywords::VIGILANCE)
        )
    );
    assert_eq!(g.blocker_capacity(blocker), 2);
    assert_eq!(g.blocker_capacity(attackers[0]), 1);
    attack(&mut g, &attackers);
    let mut removed = g.clone();
    removed.move_object(sands, Zone::Graveyard);
    removed.move_object(first, Zone::Graveyard);
    assert_eq!(removed.keywords(blocker), Keywords::LIFELINK);
    let block = |attacker| Action::Block { attacker, blocker };
    passes(&mut removed);
    act(&mut removed, block(attackers[0]));
    reject(&mut removed, block(attackers[1]));
    passes(&mut g);
    act(&mut g, block(attackers[0]));
    act(&mut g, block(attackers[1]));
    reject(&mut g, block(attackers[2]));
    act(&mut g, Action::FinishBlockers);
    // Divide first-strike damage so both Lions die before they can deal damage.
    for _ in 0..8 {
        if g.object_view(attackers[0]).zone == Zone::Graveyard {
            break;
        }
        if let Some(range) = g.damage_assignment_range() {
            act(
                &mut g,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.minimum.max(1),
                },
            );
        } else {
            act(&mut g, Action::Pass);
        }
    }
    to_main_two(&mut g);
    assert!(g.on_battlefield(blocker));
    for &id in &attackers[..2] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.state.players[0].life, STARTING_LIFE + 3 - 2);
}

#[test]
fn take_up_arms_creates_three_white_warriors_for_rush_of_battle() {
    let mut g = scenario(P);
    play(&mut g, "Take Up Arms");
    check_warriors(&g, 3);
    play(&mut g, "Rush of Battle");
    for id in g.controlled_token_ids(P) {
        assert_eq!(stats(&g, id), (3, 2));
        assert!(g.keywords(id).contains(Keywords::LIFELINK));
    }
}

#[test]
fn ramparts_taps_to_commit_before_a_creature_target_can_leave() {
    let mut g = scenario(P);
    let wall = play(&mut g, "Dazzling Ramparts");
    let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let land = put(&mut g, Q, "Island", Zone::Battlefield);
    assert_eq!(stats(&g, wall), (0, 7));
    assert!(g.keywords(wall).contains(Keywords::DEFENDER));
    reject(&mut g, ability(wall));
    g.state.objects[wall as usize].summoning_sick = false;
    let mut combat = g.clone();
    combat.state.step = Step::Attackers;
    combat.state.pending = Pending::Attackers;
    reject(&mut combat, Action::Attack { card: wall });
    g.state.players[0].mana = [1, 0, 0, 0, 0, 1];
    act(&mut g, ability(wall));
    reject(&mut g, target(land));
    act(&mut g, target(foe));
    pay(&mut g);
    assert!(g.object_view(wall).tapped);
    assert!(!g.object_view(foe).tapped);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let mut stale = g.clone();
    stale.move_object(foe, Zone::Exile);
    stale.move_object(foe, Zone::Battlefield);
    settle(&mut stale);
    assert!(stale.object_view(wall).tapped);
    assert!(!stale.object_view(foe).tapped);
    settle(&mut g);
    assert!(g.object_view(foe).tapped);
}

#[test]
fn end_hostilities_destroys_attachments_even_on_an_indestructible_creature() {
    let mut g = scenario(P);
    let mine = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let survives = put(&mut g, Q, "Darksteel Colossus", Zone::Battlefield);
    let gear = put(&mut g, Q, "Short Bow", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(survives)));
    let lock = put(&mut g, P, "Pacifism", Zone::Hand);
    cast(&mut g, lock, Some(Target::Card(survives)));
    settle(&mut g);
    let loose = put(&mut g, P, "Short Bow", Zone::Battlefield);
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    let aura = put(&mut g, P, "New Horizons", Zone::Battlefield);
    g.state.objects[aura as usize].attached_to = Some(g.object_ref(land));
    play(&mut g, "End Hostilities");
    for dead in [mine, theirs, gear, lock] {
        assert_eq!(g.object_view(dead).zone, Zone::Graveyard);
    }
    for alive in [survives, loose, land, aura] {
        assert!(g.on_battlefield(alive));
    }
}

fn morph(g: &mut Game, name: &str) -> ObjectRef {
    let card = put(g, P, name, Zone::Hand);
    act(g, Action::AnnounceMorph { card });
    pay(g);
    let receipt = g.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(receipt.method, CastMethod::Morph);
    assert_eq!(receipt.payment.iter().sum::<u32>(), 3);
    let spell = g.observe(Q).face_down_spells[0];
    assert_eq!(spell.underlying, None);
    settle(g);
    let object = g.object_ref(spell.object.card);
    let body = g.object_view(object.card);
    assert_eq!(
        (body.name, body.colors, body.power, body.toughness),
        ("", 0, 2, 2),
        "{name}"
    );
    assert_eq!(body.keywords, Keywords::NONE, "{name}");
    assert_eq!(g.observe(Q).face_down_permanents[0].underlying, None);
    assert_eq!(
        g.observe(P).face_down_permanents[0].underlying,
        Card::from_name(name)
    );
    object
}

fn turn_up(g: &mut Game, object: ObjectRef, generic: u32, symbols: &[ChoiceColor]) {
    let cost = ManaCost::with_symbols(generic, symbols);
    act(g, Action::BeginMorphFaceUp { object, cost });
    choose(g, |a| matches!(a, Action::PayFaceUp { .. }));
    assert_eq!(g.object_ref(object.card), object);
    assert!(!g.is_face_down(object));
    assert_eq!(g.counter_count(object.card, PLUS), 0);
}

#[test]
fn ordinary_morph_creatures_keep_their_printed_bodies_and_receive_no_extra_counter() {
    for (name, generic, color, size, keyword, subtype) in [
        ("War Behemoth", 4, W, (3, 6), Keywords::NONE, "Beast"),
        (
            "Sage-Eye Harrier",
            3,
            W,
            (1, 5),
            Keywords::FLYING,
            "Warrior",
        ),
        ("Glacial Stalker", 4, U, (4, 5), Keywords::NONE, "Elemental"),
        (
            "Mystic of the Hidden Way",
            2,
            U,
            (3, 2),
            Keywords::CANT_BE_BLOCKED,
            "Monk",
        ),
        (
            "Monastery Flock",
            0,
            U,
            (0, 5),
            Keywords::DEFENDER.union(Keywords::FLYING),
            "Bird",
        ),
        ("Master of Pearls", 3, W, (2, 2), Keywords::NONE, "Monk"),
        (
            "Thousand Winds",
            5,
            U,
            (5, 6),
            Keywords::FLYING,
            "Elemental",
        ),
        (
            "Kheru Spellsnatcher",
            4,
            U,
            (3, 3),
            Keywords::NONE,
            "Wizard",
        ),
    ] {
        let mut up = scenario(P);
        let ordinary = play(&mut up, name);
        let mut g = scenario(P);
        let object = morph(&mut g, name);
        g.state.players[0].mana = [0; 6];
        let double = matches!(
            name,
            "Master of Pearls" | "Thousand Winds" | "Kheru Spellsnatcher"
        );
        let colors = if double { 2 } else { 1 };
        let symbols = [color, color];
        let symbols = &symbols[..colors];
        let cost = ManaCost::with_symbols(generic, symbols);
        reject(&mut g, Action::BeginMorphFaceUp { object, cost });
        g.state.players[0].mana[5] = generic;
        g.state.players[0].mana[color.index()] = colors as u32;
        turn_up(&mut g, object, generic, symbols);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        for (game, id) in [(&up, ordinary), (&g, object.card)] {
            assert_eq!(stats(game, id), size, "{name}");
            assert_eq!(game.keywords(id), keyword, "{name}");
            assert!(game.object_view(id).has_subtype(subtype), "{name}");
        }
    }
}

#[test]
fn reveal_morph_shows_only_the_paid_card_and_separates_life_from_hand_inspection() {
    for (name, wrong, size) in [
        ("Watcher of the Roost", "Opt", (2, 1)),
        ("Dragon's Eye Savants", "Savannah Lions", (0, 6)),
    ] {
        let watcher = name.starts_with("Watcher");
        let mut ordinary = scenario(P);
        let id = play(&mut ordinary, name);
        assert_eq!(stats(&ordinary, id), size);
        assert_eq!(ordinary.state.players[0].life, STARTING_LIFE);
        let mut g = scenario(P);
        let object = morph(&mut g, name);
        let reveal = put(&mut g, P, "Absorb", Zone::Hand);
        let wrong = put(&mut g, P, wrong, Zone::Hand);
        let secret = put(&mut g, Q, "Shock", Zone::Hand);
        g.state.players[0].mana = [0; 6];
        let bad = Action::TurnFaceUpRevealing {
            object,
            reveal: g.object_ref(wrong),
        };
        reject(&mut g, bad);
        assert!(g.observe(Q).known_hand.is_empty());
        let reveal = g.object_ref(reveal);
        act(&mut g, Action::TurnFaceUpRevealing { object, reveal });
        assert_eq!(g.observe(Q).known_hand, [reveal]);
        assert_eq!(g.hand_count(P), 2);
        assert_eq!(g.object_ref(object.card), object);
        assert_eq!(g.counter_count(object.card, PLUS), 0);
        assert_eq!(stats(&g, object.card), size);
        assert_eq!(g.keywords(object.card).contains(Keywords::FLYING), watcher);
        if watcher {
            assert_eq!(g.state.players[0].life, STARTING_LIFE);
            settle(&mut g);
            assert_eq!(g.state.players[0].life, STARTING_LIFE + 2);
        } else {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(P),
                },
            );
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(Q),
                },
            );
            passes(&mut g);
            let choice = g.observe(P).hand_choice.unwrap();
            assert_eq!(choice.kind, HandChoiceKind::LookOnly);
            let seen = choice.inspected_cards.unwrap();
            assert_eq!(seen.len(), 1);
            assert_eq!(seen[0].id, secret);
            assert!(g.observe(Q).hand_choice.is_none());
            act(&mut g, Action::ChooseHandCard { object: None });
            settle(&mut g);
            assert_eq!(g.object_view(secret).zone, Zone::Hand);
            assert_eq!(g.observe(Q).known_hand, [reveal]);
        }
    }
}

#[test]
fn weaponmaster_boosts_only_another_ally_on_entry_or_turn_up() {
    for face_down in [false, true] {
        let mut g = scenario(P);
        let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let rival = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let source = if face_down {
            let object = morph(&mut g, "Efreet Weaponmaster");
            assert_eq!(stats(&g, ally), (2, 2));
            turn_up(&mut g, object, 2, &[U, ChoiceColor::Red, W]);
            object.card
        } else {
            let card = put(&mut g, P, "Efreet Weaponmaster", Zone::Hand);
            cast(&mut g, card, None);
            passes(&mut g);
            card
        };
        assert_eq!(stats(&g, source), (4, 3));
        assert!(g.keywords(source).contains(Keywords::FIRST_STRIKE));
        reject(&mut g, target(source));
        reject(&mut g, target(rival));
        act(&mut g, target(ally));
        assert_eq!(g.state.stack.len(), 1);
        let mut stale = g.clone();
        stale.move_object(ally, Zone::Exile);
        stale.move_object(ally, Zone::Battlefield);
        settle(&mut stale);
        assert_eq!(stats(&stale, ally), (2, 2));
        settle(&mut g);
        assert_eq!(stats(&g, ally), (5, 2));
        g.finish_cleanup();
        assert_eq!(stats(&g, ally), (2, 2));
    }
}

#[test]
fn mistfire_and_icefeather_have_different_turn_up_targets_and_only_aven_can_decline() {
    for (name, size) in [("Icefeather Aven", (2, 2)), ("Mistfire Weaver", (3, 1))] {
        let mut g = scenario(P);
        let ally = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let rival = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let mut ordinary = g.clone();
        let direct = play(&mut ordinary, name);
        assert_eq!(stats(&ordinary, direct), size);
        assert!(ordinary.on_battlefield(ally) && ordinary.on_battlefield(rival));
        let source = morph(&mut g, name);
        let bounce = name == "Icefeather Aven";
        if bounce {
            turn_up(&mut g, source, 1, &[ChoiceColor::Green, U]);
        } else {
            turn_up(&mut g, source, 2, &[U]);
        }
        assert_eq!(stats(&g, source.card), size);
        assert!(g.keywords(source.card).contains(Keywords::FLYING));
        if bounce {
            reject(&mut g, target(source.card));
            assert!(g.legal_actions().contains(&target(ally)));
            act(&mut g, target(rival));
            passes(&mut g);
            let mut decline = g.clone();
            act(&mut decline, Action::ChooseOptional { accept: false });
            settle(&mut decline);
            assert!(decline.on_battlefield(rival));
            act(&mut g, Action::ChooseOptional { accept: true });
            settle(&mut g);
            let returned = g.object_view(rival);
            assert_eq!((returned.zone, returned.owner), (Zone::Hand, Q));
        } else {
            reject(&mut g, target(rival));
            assert!(g.legal_actions().contains(&target(source.card)));
            act(&mut g, target(ally));
            settle(&mut g);
            assert!(g.keywords(ally).contains(Keywords::HEXPROOF));
            assert!(!g.keywords(source.card).contains(Keywords::HEXPROOF));
            g.finish_cleanup();
            assert!(!g.keywords(ally).contains(Keywords::HEXPROOF));
        }
    }
}

#[test]
fn pearls_and_winds_take_their_distinct_creature_groups_at_resolution() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let rival = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let master = morph(&mut g, "Master of Pearls");
    turn_up(&mut g, master, 3, &[W, W]);
    let fresh = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    settle(&mut g);
    let later = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    for id in [ally, fresh, master.card] {
        assert_eq!(stats(&g, id), (4, 4));
    }
    assert_eq!(stats(&g, later), (2, 2));
    assert_eq!(stats(&g, rival), (3, 3));
    g.finish_cleanup();
    assert_eq!(stats(&g, ally), (2, 2));

    let mut g = scenario(P);
    let source = morph(&mut g, "Thousand Winds");
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let rival = put(&mut g, Q, "Gladecover Scout", Zone::Battlefield);
    let safe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let island = put(&mut g, Q, "Island", Zone::Battlefield);
    for id in [source.card, ally, safe, island] {
        g.state.objects[id as usize].tapped = true;
    }
    turn_up(&mut g, source, 5, &[U, U]);
    g.state.objects[safe as usize].tapped = false;
    g.state.objects[rival as usize].tapped = true;
    settle(&mut g);
    for (id, owner) in [(ally, P), (rival, Q)] {
        let o = g.object_view(id);
        assert_eq!((o.zone, o.owner), (Zone::Hand, owner));
    }
    for id in [source.card, safe, island] {
        assert!(g.on_battlefield(id));
    }
}

#[test]
fn spellsnatcher_exiles_a_countered_spell_and_grants_one_persistent_free_cast() {
    for (name, uncounterable) in [
        ("Quick Study", false),
        ("Grizzly Bears", false),
        ("Pearl Lake Ancient", true),
    ] {
        let mut g = scenario(P);
        let source = morph(&mut g, "Kheru Spellsnatcher");
        g.state.active = Q;
        g.give_priority();
        let spell = put(&mut g, Q, name, Zone::Hand);
        cast(&mut g, spell, None);
        act(&mut g, Action::Pass);
        turn_up(&mut g, source, 4, &[U, U]);
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Spell(spell),
            },
        );
        g.move_object(source.card, Zone::Graveyard);
        settle(&mut g);
        if uncounterable {
            assert!(g.on_battlefield(spell));
            assert!(g.observe(P).exile_permissions.is_empty());
            continue;
        }
        assert_eq!(g.object_view(spell).zone, Zone::Exile);
        let permission = g.observe(P).exile_permissions[0];
        assert_eq!(permission.player, P);
        assert_eq!(permission.object, g.object_ref(spell));
        assert_eq!(permission.expiry, ExilePlayExpiry::WhileExiled);
        let action = Action::AnnounceExileFree {
            card: spell,
            face: CastFace::Normal,
            flash_surcharge: false,
        };
        act(&mut g, Action::Pass);
        assert_eq!(g.legal_actions().contains(&action), name == "Quick Study");
        next_upkeep(&mut g);
        passes(&mut g);
        passes(&mut g);
        assert_eq!(g.state.step, Step::Main1);
        g.state.players[0].mana = [0; 6];
        let mut stale = g.clone();
        stale.move_object(spell, Zone::Hand);
        stale.move_object(spell, Zone::Exile);
        reject(&mut stale, action.clone());
        act(&mut g, action);
        if g.state.announcing.is_some() {
            pay(&mut g);
        }
        assert_eq!(g.state.stack.last().unwrap().cast.unwrap().payment, [0; 6]);
        settle(&mut g);
        assert!(g.observe(P).exile_permissions.is_empty());
        if name == "Quick Study" {
            assert_eq!(g.hand_count(P), 3);
        } else {
            assert!(g.on_battlefield(spell));
            assert_eq!(g.object_view(spell).controller, P);
        }
    }
}

#[test]
fn raid_reanimates_only_a_small_friendly_creature_or_makes_a_white_bird() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Savannah Lions", Zone::Battlefield);
    let small = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let expensive = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let other = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let spell = put(&mut g, P, "Shock", Zone::Graveyard);
    let mut quiet = g.clone();
    play(&mut quiet, "Timely Hordemate");
    play(&mut quiet, "Wingmate Roc");
    assert_eq!(quiet.object_view(small).zone, Zone::Graveyard);
    assert_eq!(quiet.controlled_token_ids(P).count(), 0);
    attack(&mut g, &[attacker]);
    to_main_two(&mut g);
    g.move_object(attacker, Zone::Graveyard);
    g.state.players[0].mana = [8; 6];
    let mate = put(&mut g, P, "Timely Hordemate", Zone::Hand);
    cast(&mut g, mate, None);
    passes(&mut g);
    for invalid in [expensive, other, spell] {
        reject(&mut g, target(invalid));
    }
    act(&mut g, target(small));
    let mut stale = g.clone();
    stale.move_object(small, Zone::Exile);
    stale.move_object(small, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(small).zone, Zone::Graveyard);
    settle(&mut g);
    assert!(g.on_battlefield(small));
    assert!(!g.object_view(small).tapped);
    assert_eq!(stats(&g, mate), (3, 2));
    let roc = play(&mut g, "Wingmate Roc");
    let birds: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(birds.len(), 1);
    assert_eq!(
        g.object_view(birds[0]).card,
        Card::from_name("@token/ktk-bird").unwrap()
    );
    for id in [roc, birds[0]] {
        let body = g.object_view(id);
        assert!(body.has_subtype("Bird"));
        assert_eq!(body.colors, colors::WHITE);
        assert_eq!((body.power, body.toughness), (3, 4));
        assert_eq!(body.keywords, Keywords::FLYING);
        assert!(!body.tapped);
    }
}

#[test]
fn roc_counts_the_attackers_still_attacking_when_its_trigger_resolves() {
    let mut g = scenario(P);
    let roc = put(&mut g, P, "Wingmate Roc", Zone::Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let mut quiet = g.clone();
    attack(&mut quiet, &[ally]);
    assert!(quiet.state.stack.is_empty());
    attack(&mut g, &[roc, ally]);
    assert_eq!(g.state.players[0].life, STARTING_LIFE);
    let mut removed = g.clone();
    removed.move_object(ally, Zone::Graveyard);
    settle(&mut removed);
    assert_eq!(removed.state.players[0].life, STARTING_LIFE + 1);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, STARTING_LIFE + 2);
}

#[test]
fn suspension_field_may_exile_either_sides_large_creature_until_the_source_leaves() {
    let mut g = scenario(P);
    let small = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let own = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let borrowed = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    g.record_control(g.object_ref(borrowed), Q, None);
    let field = put(&mut g, P, "Suspension Field", Zone::Hand);
    cast(&mut g, field, None);
    passes(&mut g);
    reject(&mut g, target(small));
    assert!(g.legal_actions().contains(&target(own)));
    act(&mut g, target(borrowed));
    let mut removed = g.clone();
    removed.move_object(field, Zone::Exile);
    passes(&mut removed);
    if removed
        .legal_actions()
        .contains(&Action::ChooseOptional { accept: true })
    {
        act(&mut removed, Action::ChooseOptional { accept: true });
    }
    settle(&mut removed);
    assert!(removed.on_battlefield(borrowed));
    let mut shrunk = g.clone();
    shrunk.add_counter(borrowed, CounterKind::MinusOne, 1);
    assert_eq!(stats(&shrunk, borrowed), (2, 2));
    settle(&mut shrunk);
    assert!(shrunk.on_battlefield(borrowed));
    passes(&mut g);
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert!(declined.on_battlefield(borrowed));
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(borrowed).zone, Zone::Exile);
    let naturalize = put(&mut g, P, "Naturalize", Zone::Hand);
    cast(&mut g, naturalize, Some(Target::Card(field)));
    settle(&mut g);
    assert!(g.on_battlefield(borrowed));
    assert_eq!(g.object_view(borrowed).controller, P);
}

#[test]
fn flying_attackers_have_distinct_stat_lines_and_combat_abilities() {
    let mut g = scenario(P);
    let ground = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let hawk = put(&mut g, Q, "Healer's Hawk", Zone::Battlefield);
    let rider = play(&mut g, "Mantis Rider");
    let mantis = play(&mut g, "Highspire Mantis");
    let lammasu = play(&mut g, "Venerable Lammasu");
    for (id, size, subtype, extra) in [
        (
            rider,
            (3, 3),
            "Monk",
            Keywords::HASTE.union(Keywords::VIGILANCE),
        ),
        (mantis, (3, 3), "Insect", Keywords::TRAMPLE),
        (lammasu, (5, 4), "Lammasu", Keywords::NONE),
    ] {
        let body = g.object_view(id);
        assert!(body.has_subtype(subtype));
        assert_eq!(stats(&g, id), size);
        assert_eq!(body.keywords, Keywords::FLYING.union(extra));
        assert!(!g.can_block_pair(ground, id));
        assert!(g.can_block_pair(hawk, id));
    }
    g.state.objects[mantis as usize].summoning_sick = false;
    attack(&mut g, &[rider, mantis]);
    assert!(!g.object_view(rider).tapped);
    assert!(g.object_view(mantis).tapped);
    passes(&mut g);
    reject(
        &mut g,
        Action::Block {
            attacker: rider,
            blocker: ground,
        },
    );
    act(
        &mut g,
        Action::Block {
            attacker: mantis,
            blocker: hawk,
        },
    );
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    if g.state.pending == Pending::Damage {
        act(
            &mut g,
            Action::AssignDamage {
                target: Target::Card(hawk),
                amount: 1,
            },
        );
    }
    to_main_two(&mut g);
    assert_eq!(g.object_view(hawk).zone, Zone::Graveyard);
    // Three from Rider, two trampling over the Hawk, and one opposing lifelink.
    assert_eq!(g.state.players[1].life, STARTING_LIFE - 4);
}

#[test]
fn flying_crane_technique_grants_double_strike_even_if_untapping_is_replaced() {
    let mut g = scenario(P);
    let ready = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let tapped = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let stunned = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let rival = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    for id in [tapped, stunned, rival] {
        g.state.objects[id as usize].tapped = true;
    }
    g.add_counter(stunned, CounterKind::Stun, 1);
    play(&mut g, "Flying Crane Technique");
    let extra = Keywords::FLYING.union(Keywords::DOUBLE_STRIKE);
    for id in [ready, tapped, stunned] {
        assert_eq!(g.keywords(id), extra);
        assert_eq!(g.object_view(id).tapped, id == stunned);
    }
    assert_eq!(g.counter_count(stunned, CounterKind::Stun), 0);
    let later = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    assert!(g.object_view(rival).tapped);
    assert_eq!(g.keywords(rival), Keywords::NONE);
    assert_eq!(g.keywords(later), Keywords::NONE);
    attack(&mut g, &[ready]);
    to_main_two(&mut g);
    assert_eq!(g.state.players[1].life, STARTING_LIFE - 4);
    g.finish_cleanup();
    assert_eq!(g.keywords(ready), Keywords::NONE);
}

#[test]
fn clever_impersonator_has_a_nontargeted_nonland_choice_and_can_decline() {
    let mut g = scenario(P);
    let hidden = morph(&mut g, "Glacial Stalker");
    let hex = put(&mut g, Q, "Gladecover Scout", Zone::Battlefield);
    let aura = put(&mut g, Q, "Pacifism", Zone::Battlefield);
    let bearer = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    g.state.objects[aura as usize].attached_to = Some(g.object_ref(bearer));
    let copy = put(&mut g, P, "Clever Impersonator", Zone::Hand);
    cast(&mut g, copy, None);
    passes(&mut g);
    let pick = |id| Action::ChooseEntryCopy {
        object: Some(g.object_ref(id)),
    };
    let forbidden = pick(land);
    let scout = pick(hex);
    let anonymous = pick(hidden.card);
    let lock = pick(aura);
    reject(&mut g, forbidden);
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseEntryCopy { object: None });
    settle(&mut declined);
    assert_eq!(declined.object_view(copy).zone, Zone::Graveyard);
    let mut creature = g.clone();
    act(&mut creature, scout);
    settle(&mut creature);
    assert_eq!(creature.object_view(copy).name, "Gladecover Scout");
    assert!(creature.keywords(copy).contains(Keywords::HEXPROOF));
    let mut masked = g.clone();
    act(&mut masked, anonymous);
    settle(&mut masked);
    assert_eq!(stats(&masked, copy), (2, 2));
    assert_eq!(masked.object_view(copy).name, "");
    assert!(!masked.is_face_down(masked.object_ref(copy)));
    assert_eq!(masked.observe(Q).face_down_permanents[0].underlying, None);
    let turn = Action::BeginMorphFaceUp {
        object: masked.object_ref(copy),
        cost: ManaCost::with_symbols(4, &[U]),
    };
    reject(&mut masked, turn);
    act(&mut g, lock);
    act(&mut g, Action::ChooseAuraAttachment { object: hidden });
    settle(&mut g);
    assert_eq!(g.object_view(copy).attached_to, Some(hidden));
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(bearer)));
    assert!(g.combat_restricted(hidden.card, true));
}

fn delve(g: &mut Game, fuel: &[CardId], blue: u32, wrong: CardId) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    act(g, Action::BeginDelve);
    act(g, Action::ChooseCastCost { clause: 0 });

    let wrong = g.object_ref(wrong);
    reject(g, Action::ChooseDelver { object: wrong });
    for &id in fuel {
        let object = g.object_ref(id);
        act(g, Action::ChooseDelver { object });
        reject(g, Action::ChooseDelver { object });
    }
    act(
        g,
        Action::PayCosts {
            payment: [0, blue, 0, 0, 0, 0],
        },
    );
    for &id in fuel {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn dig_through_time_privately_takes_two_and_orders_the_other_five_without_drawing() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Dig Through Time", Zone::Hand);
    let wrong = put(&mut g, Q, "Plains", Zone::Graveyard);
    let fuel = [(); 6].map(|_| put(&mut g, P, "Forest", Zone::Graveyard));
    g.state.players[0].mana = [0, 1, 0, 0, 0, 1];
    reject(&mut g, Action::AnnounceCast { card: spell });
    g.state.players[0].mana = [0, 2, 0, 0, 0, 0];
    let deck = g.state.players[0].library.clone();
    act(&mut g, Action::AnnounceCast { card: spell });
    delve(&mut g, &fuel, 2, wrong);
    passes(&mut g);
    let view = g.observe(P).library_selection.unwrap();
    let visible: Vec<_> = view.remaining.iter().map(|row| row.id).collect();
    assert_eq!(visible, deck[1..].iter().rev().copied().collect::<Vec<_>>());
    assert!(g.observe(Q).library_selection.is_none());
    reject(&mut g, Action::SelectLibrary { card: deck[0] });
    act(&mut g, Action::SelectLibrary { card: deck[3] });
    reject(&mut g, Action::FinishLibrarySelection);
    act(&mut g, Action::SelectLibrary { card: deck[7] });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    assert!(g.observe(Q).library_selection.is_none());
    for index in [1, 6, 4, 2, 5] {
        act(&mut g, Action::OrderLibraryBottom { card: deck[index] });
    }
    settle(&mut g);
    for id in [deck[7], deck[3]] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
    assert_eq!(
        &g.state.players[0].library[..],
        &[deck[5], deck[2], deck[4], deck[6], deck[1], deck[0]]
    );
    assert!(g.observe(Q).known_hand.is_empty());
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
}

#[test]
fn cruise_draws_three_while_adrift_puts_a_borrowed_nonland_on_its_owners_library() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Treasure Cruise", Zone::Hand);
    let wrong = put(&mut g, Q, "Plains", Zone::Graveyard);
    let fuel = [(); 7].map(|_| put(&mut g, P, "Forest", Zone::Graveyard));
    g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, Action::AnnounceCast { card: spell });
    g.state.players[0].mana = [0, 1, 0, 0, 0, 0];
    act(&mut g, Action::AnnounceCast { card: spell });
    delve(&mut g, &fuel, 1, wrong);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 3);
    assert_eq!(g.hand_count(P), 3);
    let mut g = scenario(P);
    let ally = put(&mut g, Q, "Mind Stone", Zone::Battlefield);
    g.record_control(g.object_ref(ally), P, None);
    let land = put(&mut g, Q, "Forest", Zone::Battlefield);
    let wrong = put(&mut g, Q, "Plains", Zone::Graveyard);
    let fuel = [(); 5].map(|_| put(&mut g, P, "Island", Zone::Graveyard));
    let spell = put(&mut g, P, "Set Adrift", Zone::Hand);
    g.state.players[0].mana = [0, 1, 0, 0, 0, 0];
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(land));
    act(&mut g, target(ally));
    delve(&mut g, &fuel, 1, wrong);
    let mut stale = g.clone();
    stale.move_object(ally, Zone::Exile);
    stale.move_object(ally, Zone::Battlefield);
    settle(&mut stale);
    assert!(stale.on_battlefield(ally));
    for id in fuel {
        assert_eq!(stale.object_view(id).zone, Zone::Exile);
    }
    settle(&mut g);
    assert_eq!(g.top_library_card(Q), Some(ally));
    assert_eq!(g.object_view(ally).zone, Zone::Library);
}

#[test]
fn waterwhirl_can_target_zero_or_two_and_only_returns_the_same_incarnations() {
    let mut g = scenario(Q);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let rival = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, P, "Waterwhirl", Zone::Hand);
    act(&mut g, Action::Pass);
    let mut empty = g.clone();
    announce(&mut empty, spell, &[]);
    settle(&mut empty);
    assert!(empty.on_battlefield(ally) && empty.on_battlefield(rival));
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, target(ally));
    reject(&mut g, target(ally));
    act(&mut g, target(rival));
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(ally, Zone::Exile);
    stale.move_object(ally, Zone::Battlefield);
    settle(&mut stale);
    assert!(stale.on_battlefield(ally));
    assert_eq!(stale.object_view(rival).zone, Zone::Hand);
    settle(&mut g);
    for (id, owner) in [(ally, P), (rival, Q)] {
        let returned = g.object_view(id);
        assert_eq!((returned.zone, returned.owner), (Zone::Hand, owner));
    }
}

#[test]
fn blinding_spray_shrinks_only_current_opponents_and_draws_even_on_an_empty_board() {
    let mut g = scenario(P);
    let mut empty = g.clone();
    play(&mut empty, "Blinding Spray");
    assert_eq!(empty.state.players[0].cards_drawn_this_turn, 1);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    play(&mut g, "Blinding Spray");
    let later = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    assert_eq!(stats(&g, ally), (2, 2));
    assert_eq!(stats(&g, bear), (-2, 2));
    assert_eq!(stats(&g, giant), (-1, 3));
    assert_eq!(stats(&g, later), (3, 3));
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    g.finish_cleanup();
    assert_eq!(stats(&g, bear), (2, 2));
    assert_eq!(stats(&g, giant), (3, 3));
}

#[test]
fn icy_blast_uses_exactly_x_targets_and_checks_ferocious_once_at_resolution() {
    let mut g = scenario(P);
    let hidden = morph(&mut g, "Glacial Stalker");
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let rival = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.state.objects[rival as usize].tapped = true;
    let spell = put(&mut g, P, "Icy Blast", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    let mut zero = g.clone();
    act(&mut zero, Action::ChooseX { value: 0 });
    if zero.legal_actions().contains(&Action::FinishTargets) {
        act(&mut zero, Action::FinishTargets);
    }
    pay(&mut zero);
    settle(&mut zero);
    assert!(!zero.object_view(ally).tapped);
    act(&mut g, Action::ChooseX { value: 2 });
    act(&mut g, target(ally));
    reject(&mut g, target(ally));
    reject(&mut g, Action::FinishTargets);
    act(&mut g, target(rival));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    let mut normal = g.clone();
    settle(&mut normal);
    assert!(normal.object_view(ally).tapped);
    next_upkeep(&mut normal);
    assert!(!normal.object_view(rival).tapped);
    turn_up(&mut g, hidden, 4, &[U]);
    settle(&mut g);
    g.move_object(hidden.card, Zone::Graveyard);
    assert!(g.object_view(ally).tapped);
    next_upkeep(&mut g);
    assert!(g.object_view(rival).tapped);
    next_upkeep(&mut g);
    assert!(g.object_view(ally).tapped);
    next_upkeep(&mut g);
    assert!(!g.object_view(rival).tapped);
    next_upkeep(&mut g);
    assert!(!g.object_view(ally).tapped);
}

fn scion_pump(g: &mut Game, card: CardId) {
    act(g, ability(card));
    pay(g);
    settle(g);
}

#[test]
fn scion_trades_toughness_for_power_until_cleanup_and_can_die_from_repeated_activations() {
    let mut g = scenario(P);
    let card = play(&mut g, "Scion of Glaciers");
    assert_eq!(stats(&g, card), (2, 5));
    g.state.players[0].mana = [0, 5, 0, 0, 0, 0];
    for _ in 0..2 {
        scion_pump(&mut g, card);
    }
    assert_eq!(stats(&g, card), (4, 3));
    assert_eq!(g.state.players[0].mana, [0, 3, 0, 0, 0, 0]);
    let mut expired = g.clone();
    expired.finish_cleanup();
    assert_eq!(stats(&expired, card), (2, 5));
    for _ in 0..3 {
        scion_pump(&mut g, card);
    }
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
}

#[test]
fn stubborn_denial_only_offers_payment_for_a_noncreature_without_ferocious() {
    let mut g = scenario(Q);
    let blocker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Hand);
    let bolt = put(&mut g, Q, "Shock", Zone::Hand);
    let denial = put(&mut g, P, "Stubborn Denial", Zone::Hand);
    cast(&mut g, bear, None);
    cast(&mut g, bolt, Some(Target::Player(P)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::AnnounceCast { card: denial });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Spell(bear),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Spell(bolt),
        },
    );
    pay(&mut g);
    let mut fierce = g.clone();
    fierce.add_counter(blocker, PLUS, 1);
    settle(&mut fierce);
    assert_eq!(fierce.state.players[0].life, STARTING_LIFE);
    assert!(fierce.on_battlefield(bear));
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.state.players[0].life, STARTING_LIFE);
    choose(
        &mut g,
        |a| matches!(a,Action::PayResolutionMana{payment} if payment.iter().sum::<u32>()==1),
    );
    settle(&mut g);
    assert_eq!(g.state.players[0].life, STARTING_LIFE - 2);
    assert!(g.on_battlefield(bear));
}

#[test]
fn quiet_contemplation_targets_before_payment_and_freezes_for_exactly_one_untap() {
    let mut g = scenario(P);
    play(&mut g, "Quiet Contemplation");
    let ally = play(&mut g, "Bear Cub");
    let rival = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, P, "Divination", Zone::Hand);
    cast(&mut g, spell, None);
    reject(&mut g, target(ally));
    act(&mut g, target(rival));
    let mut stale = g.clone();
    stale.move_object(rival, Zone::Exile);
    settle(&mut stale);
    assert_eq!(stale.state.players[0].cards_drawn_this_turn, 2);
    passes(&mut g);
    assert!(!g.object_view(rival).tapped);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert!(!decline.object_view(rival).tapped);
    choose(
        &mut g,
        |a| matches!(a,Action::PayResolutionMana{payment} if payment.iter().sum::<u32>()==1),
    );
    assert!(g.object_view(rival).tapped);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    next_upkeep(&mut g);
    assert!(g.object_view(rival).tapped);
    next_upkeep(&mut g);
    next_upkeep(&mut g);
    assert!(!g.object_view(rival).tapped);
}

#[test]
fn pearl_lake_ancient_resists_countering_then_returns_three_controlled_lands_as_a_cost() {
    let mut g = scenario(Q);
    let ancient = put(&mut g, P, "Pearl Lake Ancient", Zone::Hand);
    let counter = put(&mut g, Q, "Cancel", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, ancient, None);
    act(&mut g, Action::Pass);
    cast(&mut g, counter, Some(Target::Spell(ancient)));
    settle(&mut g);
    assert_eq!(stats(&g, ancient), (6, 7));
    act(&mut g, Action::Pass);
    let spell = put(&mut g, P, "Quick Study", Zone::Hand);
    cast(&mut g, spell, None);
    passes(&mut g);
    assert_eq!(stats(&g, ancient), (7, 8));
    settle(&mut g);
    let a = put(&mut g, P, "Island", Zone::Battlefield);
    let b = put(&mut g, P, "Forest", Zone::Battlefield);
    let foreign = put(&mut g, Q, "Forest", Zone::Battlefield);
    act(&mut g, Action::Pass);
    reject(&mut g, ability(ancient));
    let stolen = put(&mut g, Q, "Island", Zone::Battlefield);
    g.record_control(g.object_ref(stolen), P, None);
    act(&mut g, ability(ancient));
    let [first, second, third, invalid] =
        [a, b, stolen, foreign].map(|id| Action::ChooseAdditionalCost {
            object: g.object_ref(id),
        });
    act(&mut g, first.clone());
    reject(&mut g, first);
    act(&mut g, second);
    reject(&mut g, invalid);
    act(&mut g, third);
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    assert!(g.on_battlefield(ancient));
    assert!(g.on_battlefield(foreign));
    for id in [a, b, stolen] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
    assert_eq!(g.object_view(stolen).owner, Q);
    let mut stale = g.clone();
    stale.move_object(ancient, Zone::Exile);
    stale.move_object(ancient, Zone::Battlefield);
    settle(&mut stale);
    assert!(stale.on_battlefield(ancient));
    settle(&mut g);
    assert_eq!(g.object_view(ancient).zone, Zone::Hand);
}

#[test]
fn turning_up_the_mystic_before_blockers_stops_a_block_but_later_keeps_it_blocked() {
    let mut g = scenario(P);
    let creature = morph(&mut g, "Mystic of the Hidden Way");
    let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.state.objects[creature.card as usize].summoning_sick = false;
    attack(&mut g, &[creature.card]);
    assert!(g.can_block_pair(blocker, creature.card));
    let mut early = g.clone();
    turn_up(&mut early, creature, 2, &[U]);
    assert!(!early.can_block_pair(blocker, creature.card));
    to_main_two(&mut early);
    assert_eq!(early.state.players[1].life, STARTING_LIFE - 3);
    passes(&mut g);
    act(
        &mut g,
        Action::Block {
            attacker: creature.card,
            blocker,
        },
    );
    act(&mut g, Action::FinishBlockers);
    g.state.players[0].mana = [0, 1, 0, 0, 0, 2];
    turn_up(&mut g, creature, 2, &[U]);
    to_main_two(&mut g);
    assert_eq!(g.state.players[1].life, STARTING_LIFE);
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(g.object_view(creature.card).zone, Zone::Graveyard);
}

#[test]
fn a_countered_attacker_has_vigilance_and_flight_until_the_respective_sources_leave() {
    let mut g = scenario(P);
    let vigilant = put(&mut g, P, "Brave the Sands", Zone::Battlefield);
    let flight = put(&mut g, P, "Abzan Falconer", Zone::Battlefield);
    let cub = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let guard = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.add_counter(cub, PLUS, 1);
    attack(&mut g, &[cub]);
    assert!(!g.object_view(cub).tapped);
    assert!(!g.can_block_pair(guard, cub));
    g.move_object(flight, Zone::Graveyard);
    assert_eq!(g.keywords(cub), Keywords::VIGILANCE);
    g.move_object(vigilant, Zone::Graveyard);
    assert_eq!(g.keywords(cub), Keywords::NONE);
    assert!(!g.object_view(cub).tapped);
    passes(&mut g);
    act(
        &mut g,
        Action::Block {
            attacker: cub,
            blocker: guard,
        },
    );
    act(&mut g, Action::FinishBlockers);
    to_main_two(&mut g);
    assert_eq!(g.object_view(cub).zone, Zone::Graveyard);
    assert_eq!(g.object_view(guard).zone, Zone::Graveyard);
}
