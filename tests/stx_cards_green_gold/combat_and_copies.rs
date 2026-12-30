use super::*;
use crate::support::{put, reject, scenario, stats};

fn declare(g: &mut Game, cards: &[CardId]) {
    reach(g, |g| g.state.pending == Pending::Attackers);
    for &card in cards {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}
fn blockers(g: &mut Game) {
    reach(g, |g| g.legal_actions().contains(&Action::FinishBlockers));
}
fn through_damage(g: &mut Game) {
    for _ in 0..50 {
        if g.state.step == Step::Main2 && g.state.pending == Pending::Priority {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::AssignDamage { .. }
                    | Action::FinishBlockers
            )
        });
    }
    panic!("combat did not finish");
}
fn cheap_spell(g: &mut Game, p: Player) -> CardId {
    let card = put(g, p, "Shock", Zone::Hand);
    begin_cast(g, card, None, None, &[Target::Player(p.other())]);
    card
}

#[test]
fn flying_deathtouch_trample_lifelink_and_menace_change_legal_blocks_and_dealt_combat_damage() {
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Moldering Karok", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
    declare(&mut g, &[attacker]);
    blockers(&mut g);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    through_damage(&mut g);
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(
        (
            g.state.players[p.index()].life,
            g.state.players[p.other().index()].life
        ),
        (23, 18)
    );
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Needlethorn Drake", Zone::Battlefield);
    let ground = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let flyer = put(&mut g, p.other(), "Shivan Dragon", Zone::Battlefield);
    declare(&mut g, &[attacker]);
    blockers(&mut g);
    reject(
        &mut g,
        Action::Block {
            attacker,
            blocker: ground,
        },
    );
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: flyer,
        },
    );
    act(&mut g, Action::FinishBlockers);
    through_damage(&mut g);
    assert_eq!(g.object_view(flyer).zone, Zone::Graveyard);
    assert_eq!(g.object_view(attacker).zone, Zone::Graveyard);
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Relic Sloth", Zone::Battlefield);
    let one = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let two = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    declare(&mut g, &[attacker]);
    assert!(!g.object_view(attacker).tapped);
    blockers(&mut g);
    let mut none = g.clone();
    checked(&mut none, Action::FinishBlockers);
    through_damage(&mut none);
    assert_eq!(none.state.players[p.other().index()].life, 16);
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: one,
        },
    );
    reject(&mut g, Action::FinishBlockers);
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: two,
        },
    );
    checked(&mut g, Action::FinishBlockers);
    through_damage(&mut g);
    assert_eq!(g.object_view(attacker).zone, Zone::Graveyard);
}

#[test]
fn ward_uses_the_printed_life_cost_and_does_not_tax_the_controller() {
    for (name, price, keyword) in [
        ("Owlin Shieldmage", 3, Keywords::FLYING),
        ("Sire of Seven Deaths", 7, Keywords::REACH),
        ("Purging Stormbrood", 2, Keywords::FLYING),
    ] {
        let p = Player::P1;
        let mut g = scenario(p);
        let ward = put(&mut g, p, name, Zone::Battlefield);
        assert!(g.keywords(ward).contains(keyword));
        let (power, toughness) = stats(&g, ward);
        let mut own = g.clone();
        let grow = put(&mut own, p, "Giant Growth", Zone::Hand);
        begin_cast(&mut own, grow, None, None, &[Target::Card(ward)]);
        finish(&mut own);
        assert_eq!(stats(&own, ward), (power + 3, toughness + 3));
        assert_eq!(own.state.players[p.index()].life, 20);
        let kill = put(&mut g, p.other(), "Murder", Zone::Hand);
        priority(&mut g, p.other());
        begin_cast(&mut g, kill, None, None, &[Target::Card(ward)]);
        reach(&mut g, |g| {
            g.legal_actions().contains(&Action::DeclineResolutionLife)
        });
        assert_eq!(g.actor(), Some(p.other()));
        let mut short = g.clone();
        short.state.players[p.other().index()].life = price - 1;
        reject(&mut short, Action::PayResolutionLife);
        checked(&mut short, Action::DeclineResolutionLife);
        finish(&mut short);
        assert!(short.on_battlefield(ward));
        let mut decline = g.clone();
        checked(&mut decline, Action::DeclineResolutionLife);
        finish(&mut decline);
        assert_eq!(decline.object_view(ward).zone, Zone::Battlefield);
        assert_eq!(decline.state.players[p.other().index()].life, 20);
        checked(&mut g, Action::PayResolutionLife);
        finish(&mut g);
        assert_eq!(g.object_view(ward).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.other().index()].life, 20 - price);
    }
}

#[test]
fn one_cast_and_a_rootha_copy_trigger_two_magecraft_growths_and_only_the_original_is_a_cast() {
    let p = Player::P0;
    let mut g = scenario(p);
    let lore = put(&mut g, p, "Lorehold Pledgemage", Zone::Battlefield);
    let counters = put(&mut g, p, "Quandrix Pledgemage", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Quandrix Pledgemage", Zone::Battlefield);
    let rootha = put(&mut g, p, "Rootha, Mercurial Artist", Zone::Battlefield);
    assert!(g.keywords(lore).contains(Keywords::FIRST_STRIKE));
    let spell = cheap_spell(&mut g, p);
    reach(&mut g, |g| {
        g.state.pending == Pending::Priority && g.state.stack.len() == 1
    });
    assert_eq!(stats(&g, lore), (3, 2));
    assert_eq!(g.counter_count(counters, CounterKind::PlusOne), 1);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, ability(rootha, 0));
    g.state.players[p.index()].mana[5] = 2;
    act(&mut g, ability(rootha, 0));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Spell(spell),
        },
    );
    let wrong = g.object_ref(lore);
    reject(&mut g, Action::ChooseAdditionalCost { object: wrong });
    let returned = g.object_ref(rootha);
    checked(&mut g, Action::ChooseAdditionalCost { object: returned });
    pay(&mut g);
    assert_eq!(g.object_view(rootha).zone, Zone::Hand);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    reach(&mut g, |g| {
        g.legal_actions().contains(&Action::FinishStackTargets)
    });
    let mut same = g.clone();
    checked(&mut same, Action::FinishStackTargets);
    finish(&mut same);
    assert_eq!(same.state.players[p.other().index()].life, 16);
    act(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(p),
        },
    );
    checked(&mut g, Action::FinishStackTargets);
    finish(&mut g);
    assert_eq!(
        (
            g.state.players[p.index()].life,
            g.state.players[p.other().index()].life
        ),
        (18, 18)
    );
    assert_eq!(stats(&g, lore), (4, 2));
    assert_eq!(stats(&g, counters), (4, 4));
    assert_eq!(stats(&g, other), (2, 2));
    assert_eq!(g.state.players[p.index()].instant_sorcery_cast_this_turn, 1);
    next_main(&mut g);
    assert_eq!(stats(&g, lore), (2, 2));
    assert_eq!(stats(&g, counters), (4, 4));
}

#[test]
fn a_targeted_magecraft_bonus_can_grow_an_enemy_and_separate_choices_can_grant_both_keywords() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Silverquill Apprentice", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let own = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    cheap_spell(&mut g, p);
    reach(&mut g, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    for id in [own, enemy] {
        let mut b = g.clone();
        checked(
            &mut b,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
        finish(&mut b);
        assert_eq!(stats(&b, id), if id == own { (3, 2) } else { (4, 3) });
        next_main(&mut b);
        assert_eq!(stats(&b, id), if id == own { (2, 2) } else { (3, 3) });
    }
    let mut g = scenario(p);
    let source = put(&mut g, p, "Silverquill Pledgemage", Zone::Battlefield);
    for (index, expected) in [(0, Keywords::FLYING), (1, Keywords::LIFELINK)] {
        cheap_spell(&mut g, p);
        reach(&mut g, |g| {
            g.legal_actions().contains(&Action::ChooseKeyword { index })
        });
        checked(&mut g, Action::ChooseKeyword { index });
        finish(&mut g);
        assert!(g.keywords(source).contains(expected));
    }
    assert!(
        g.keywords(source)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    next_main(&mut g);
    assert!(!g.keywords(source).contains(Keywords::FLYING));
    assert!(!g.keywords(source).contains(Keywords::LIFELINK));
}

#[test]
fn spell_value_controls_the_extra_counter_and_one_turn_of_permission_to_attack_or_evade() {
    let p = Player::P0;
    let mut root = scenario(p);
    let defender = put(&mut root, p, "Prismari Pledgemage", Zone::Battlefield);
    let evasive = put(&mut root, p, "Prismari Apprentice", Zone::Battlefield);
    let blocker = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    let mut no = root.clone();
    reach(&mut no, |g| g.state.pending == Pending::Attackers);
    reject(&mut no, Action::Attack { card: defender });
    act(&mut no, Action::Attack { card: evasive });
    act(&mut no, Action::FinishAttackers);
    blockers(&mut no);
    act(
        &mut no,
        Action::Block {
            attacker: evasive,
            blocker,
        },
    );
    for expensive in [false, true] {
        let mut g = root.clone();
        if expensive {
            let card = put(&mut g, p, "Silver Scrutiny", Zone::Hand);
            begin_cast(&mut g, card, None, Some(3), &[]);
        } else {
            cheap_spell(&mut g, p);
        }
        reach(&mut g, |g| {
            g.state.pending == Pending::Priority && g.state.stack.len() == 1
        });
        assert_eq!(
            g.counter_count(evasive, CounterKind::PlusOne),
            u64::from(expensive)
        );
        finish(&mut g);
        declare(&mut g, &[defender, evasive]);
        blockers(&mut g);
        reject(
            &mut g,
            Action::Block {
                attacker: evasive,
                blocker,
            },
        );
        act(
            &mut g,
            Action::Block {
                attacker: defender,
                blocker,
            },
        );
        checked(&mut g, Action::FinishBlockers);
        through_damage(&mut g);
        assert_eq!(
            g.state.players[p.other().index()].life,
            if expensive { 17 } else { 16 }
        );
        assert_eq!(
            g.counter_count(evasive, CounterKind::PlusOne),
            u64::from(expensive)
        );
    }
}

#[test]
fn an_attack_cost_reduction_uses_the_muses_own_power_at_resolution_and_only_the_next_matching_spell()
 {
    let p = Player::P1;
    let mut g = scenario(p);
    let muse = put(&mut g, p, "Maelstrom Muse", Zone::Battlefield);
    let forest = put(&mut g, p, "Forest", Zone::Battlefield);
    declare(&mut g, &[muse]);
    let grow = put(&mut g, p, "Giant Growth", Zone::Hand);
    checked(&mut g, Action::TapMana { card: forest });
    begin_cast(&mut g, grow, None, None, &[Target::Card(muse)]);
    finish(&mut g);
    let reduction = |g: &Game| {
        g.observe(p).players[p.index()]
            .turn_cast_grants
            .map_or(0, |x| x.next_instant_sorcery_generic_reduction)
    };
    assert_eq!(reduction(&g), 5);
    blockers(&mut g);
    act(&mut g, Action::FinishBlockers);
    through_damage(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 15);
    let creature = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
    begin_cast(&mut g, creature, None, None, &[]);
    finish(&mut g);
    assert_eq!(reduction(&g), 5);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    begin_cast(&mut g, spell, None, None, &[]);
    assert_eq!(reduction(&g), 0);
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
}

#[test]
fn an_own_creature_spell_discards_legendary_status_only_on_the_copy() {
    let p = Player::P1;
    let mut g = scenario(p);
    let real = put(&mut g, p, "Killian, Ink Duelist", Zone::Hand);
    let copy = put(&mut g, p, "Double Major", Zone::Hand);
    begin_cast(&mut g, real, None, None, &[]);
    begin_cast(&mut g, copy, None, None, &[Target::Spell(real)]);
    finish(&mut g);
    let all: Vec<_> = g
        .observe(p)
        .objects
        .into_iter()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && o.card == Card::from_name("Killian, Ink Duelist").unwrap()
        })
        .collect();
    assert_eq!(all.len(), 2);
    for obj in all {
        assert_eq!(obj.is_legendary(), obj.id == real);
        assert_eq!(obj.is_token(), obj.id != real);
        assert_eq!((obj.power, obj.toughness), (2, 2));
        assert!(
            obj.keywords
                .contains(Keywords::MENACE.union(Keywords::LIFELINK))
        );
    }
}
