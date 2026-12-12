use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn make(g: &mut Game, p: Player, name: &str) -> CardId {
    let card = Card::from_name(name).unwrap();
    g.create_token_batch_capture(p, card, 1, false, None, true)[0].card
}

#[test]
fn fixed_tokens_have_their_printed_characteristics_and_ability_presence() {
    let p = Player::P1;
    for (name, power, toughness, colors, subtype, kw, has_abilities) in [
        (
            "@token/4358ca2f014ed2976091b033",
            1,
            1,
            1,
            "Human",
            Keywords::NONE,
            false,
        ),
        (
            "@token/spirit_1_1_white_flying",
            1,
            1,
            1,
            "Spirit",
            Keywords::FLYING,
            true,
        ),
        (
            "@token/mid-roost-bird",
            1,
            1,
            2,
            "Bird",
            Keywords::FLYING,
            true,
        ),
        (
            "@token/6570bb4cb1a0220e62f056e8",
            1,
            1,
            4,
            "Bat",
            Keywords::FLYING,
            true,
        ),
        (
            "@token/mid-decayed-zombie",
            2,
            2,
            4,
            "Zombie",
            Keywords::DECAYED,
            true,
        ),
        ("@token/snc-devil", 1, 1, 8, "Devil", Keywords::NONE, true),
        (
            "@token/647bd80530887c5883731b9c",
            4,
            4,
            16,
            "Beast",
            Keywords::NONE,
            false,
        ),
        (
            "@token/mid-green-insect",
            3,
            3,
            16,
            "Insect",
            Keywords::NONE,
            false,
        ),
        (
            "@token/mid-reach-spider",
            1,
            2,
            16,
            "Spider",
            Keywords::REACH,
            true,
        ),
        ("@token/hob-wolf", 2, 2, 16, "Wolf", Keywords::NONE, false),
        (
            "@token/mid-hungry-vampire",
            3,
            1,
            12,
            "Vampire",
            Keywords::TRAMPLE
                .union(Keywords::LIFELINK)
                .union(Keywords::HASTE),
            true,
        ),
    ] {
        let mut g = scenario(p);
        let id = make(&mut g, p, name);
        let v = g.object_view(id);
        assert!(
            v.is_token() && v.is_creature() && v.has_subtype(subtype),
            "{name}"
        );
        assert_eq!(
            (v.power, v.toughness, v.colors, v.keywords),
            (power, toughness, colors, kw),
            "{name}"
        );
        assert_eq!(g.object_has_rules_abilities(id), has_abilities, "{name}");
    }
}

#[test]
fn elemental_ooze_and_treefolk_recalculate_while_the_menace_zombie_keeps_its_creation_size() {
    let p = Player::P1;
    let mut g = scenario(p);
    let instant = put(&mut g, p, "Shock", Zone::Graveyard);
    put(&mut g, p, "Divination", Zone::Graveyard);
    put(&mut g, p, "Goldhound", Zone::Graveyard);
    let flashback = put(&mut g, p, "Think Twice", Zone::Exile);
    put(&mut g, p.other(), "Think Twice", Zone::Exile);
    put(&mut g, p.other(), "Forest", Zone::Graveyard);
    put(&mut g, p, "Forest", Zone::Battlefield);
    put(&mut g, p.other(), "Island", Zone::Battlefield);
    let elemental = make(&mut g, p, "@token/mid-storm-elemental");
    let ooze = make(&mut g, p, "@token/mid-scaling-ooze");
    let tree = make(&mut g, p, "@token/mid-wrenn-treefolk");
    for (id, sub, color, kw, expected) in [
        (elemental, "Elemental", 8, Keywords::TRAMPLE, (3, 3)),
        (ooze, "Ooze", 16, Keywords::NONE, (4, 5)),
        (tree, "Treefolk", 16, Keywords::REACH, (1, 1)),
    ] {
        let v = g.object_view(id);
        assert!(v.is_token() && v.has_subtype(sub));
        assert_eq!(
            (v.colors, v.keywords, stats(&g, id)),
            (color, kw, expected),
            "{sub}"
        );
    }
    let sized = Card::from_name("@token/mid-menace-zombie").unwrap();
    g.create_sized_token(p, sized, 4);
    g.advance_replacements(false);
    let zombie = g
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.card == sized && o.zone == Zone::Battlefield)
        .unwrap();
    assert!(zombie.is_token() && zombie.has_subtype("Zombie"));
    assert_eq!(
        (
            zombie.colors,
            zombie.keywords,
            zombie.power,
            zombie.toughness
        ),
        (6, Keywords::MENACE, 4, 4)
    );
    g.move_object(instant, Zone::Hand);
    g.move_object(flashback, Zone::Library);
    put(&mut g, p, "Island", Zone::Battlefield);
    assert_eq!(stats(&g, elemental), (1, 1));
    assert_eq!(stats(&g, ooze), (3, 4));
    assert_eq!(stats(&g, tree), (2, 2));
    assert_eq!(stats(&g, zombie.id), (4, 4));
}

#[test]
fn the_roost_bird_can_only_block_fliers_and_a_decayed_attacker_is_sacrificed() {
    let p = Player::P0;
    let mut g = scenario(p);
    let ground = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let flier = put(&mut g, p, "Healer's Hawk", Zone::Battlefield);
    let bird = make(&mut g, p.other(), "@token/mid-roost-bird");
    let defender = make(&mut g, p.other(), "@token/mid-decayed-zombie");
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for card in [ground, flier] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    for _ in 0..6 {
        if matches!(g.state.pending, Pending::Blockers) {
            break;
        }
        act(&mut g, Action::Pass);
    }
    reject(
        &mut g,
        Action::Block {
            blocker: bird,
            attacker: ground,
        },
    );
    reject(
        &mut g,
        Action::Block {
            blocker: defender,
            attacker: ground,
        },
    );
    act(
        &mut g,
        Action::Block {
            blocker: bird,
            attacker: flier,
        },
    );
    let mut g = scenario(p);
    let zombie = make(&mut g, p, "@token/mid-decayed-zombie");
    g.state.objects[zombie as usize].summoning_sick = false;
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: zombie });
    act(&mut g, Action::FinishAttackers);
    settle(&mut g);
    assert!(g.on_battlefield(zombie));
    assert!(
        g.observe(p)
            .delayed_sacrifices
            .iter()
            .any(|r| r.end_combat && r.tokens.contains(&g.object_ref(zombie)))
    );
    g.begin_step(Step::EndCombat);
    g.prepare_triggers();
    settle(&mut g);
    assert!(!g.on_battlefield(zombie));
    assert_eq!(
        g.state.players[p.index()].permanents_sacrificed_this_turn,
        1
    );
}

#[test]
fn the_clue_draws_after_sacrifice_and_the_dying_devil_deals_targeted_damage() {
    let p = Player::P0;
    let mut g = scenario(p);
    let clue = make(&mut g, p, "@token/a5a792437637731d892720f8");
    let v = g.object_view(clue);
    assert!(v.is_token() && v.has_subtype("Clue"));
    assert_eq!((v.kinds, v.colors), (16, 0));
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    act(
        &mut g,
        Action::Activate {
            card: clue,
            ability: 0,
            target: None,
            payment: [0, 0, 0, 0, 0, 2],
            counter_payment: Counters::default(),
        },
    );
    assert!(!g.on_battlefield(clue));
    assert_eq!(g.hand_count(p), 0);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
    let devil = make(&mut g, p, "@token/snc-devil");
    g.move_object(devil, Zone::Graveyard);
    g.prepare_triggers();
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 19);
}

#[test]
fn teferis_emblem_adds_off_turn_untaps_and_draws_and_wrenn_removes_the_hand_limit() {
    let p = Player::P1;
    let mut g = scenario(p.other());
    let land = put(&mut g, p, "Island", Zone::Battlefield);
    let creature = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.state.objects[land as usize].tapped = true;
    g.state.objects[creature as usize].tapped = true;
    g.create_emblem(
        p,
        Card::from_name("@emblem/mid-teferi-who-slows-the-sunset").unwrap(),
    );
    g.create_emblem(p, Card::from_name("@emblem/mid-wrenn-and-seven").unwrap());
    assert_eq!(g.maximum_hand_size(p), None);
    assert_eq!(g.maximum_hand_size(p.other()), Some(7));
    g.untap_active_player();
    assert!(!g.object_view(land).tapped && !g.object_view(creature).tapped);
    g.state.step = Step::Upkeep;
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.state.step, Step::Draw);
    for player in [p, p.other()] {
        assert_eq!(g.hand_count(player), 1);
    }
}
