use super::*;

fn declare(game: &mut Game, creatures: &[CardId]) {
    reach(game, &Action::Attack { card: creatures[0] });
    for &card in creatures {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn the_professors_combat_target_survives_its_departure_and_the_orator_samples_only_its_own_team() {
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    let professor = put(&mut root, p, "Combat Professor", Zone::Battlefield);
    let orator = put(&mut root, p, "Thunderous Orator", Zone::Battlefield);
    let hawk = put(&mut root, p, "Vampire Nighthawk", Zone::Battlefield);
    put(&mut root, p, "Unwilling Ingredient", Zone::Battlefield);
    let opposing = put(&mut root, q, "Zetalpa, Primal Dawn", Zone::Battlefield);
    let remove = put(&mut root, p, "Murder", Zone::Hand);
    let bounce = put(&mut root, p, "Unsummon", Zone::Hand);
    for _ in 0..4 {
        put(&mut root, p, "Swamp", Zone::Battlefield);
    }
    let island = put(&mut root, p, "Island", Zone::Battlefield);
    assert!(
        visible(&root, p, professor)
            .keywords
            .contains(Keywords::FLYING)
    );
    reach(&mut root, &target(orator));
    reject(&mut root, target(opposing));
    act(&mut root, target(orator));
    finish_if_asked(&mut root);
    for id in root
        .observe(p)
        .objects
        .into_iter()
        .filter(|o| o.controller == p && o.zone == Zone::Battlefield && o.name == "Swamp")
        .take(3)
        .map(|o| o.id)
        .collect::<Vec<_>>()
    {
        act(&mut root, Action::TapMana { card: id });
    }
    cast(&mut root, remove, Some(Target::Card(professor)));
    settle(&mut root);
    assert_eq!(
        (
            visible(&root, p, orator).power,
            visible(&root, p, orator).toughness
        ),
        (3, 2)
    );
    assert!(
        visible(&root, p, orator)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    declare(&mut root, &[orator]);
    for keep in [false, true] {
        let mut game = root.clone();
        if !keep {
            act(&mut game, Action::TapMana { card: island });
            cast(&mut game, bounce, Some(Target::Card(hawk)));
        }
        settle(&mut game);
        let attacking = visible(&game, q, orator);
        assert!(!attacking.tapped);
        assert!(attacking.keywords.contains(Keywords::MENACE));
        for keyword in [Keywords::FLYING, Keywords::LIFELINK, Keywords::DEATHTOUCH] {
            assert_eq!(attacking.keywords.contains(keyword), keep);
        }
        for keyword in [
            Keywords::DOUBLE_STRIKE,
            Keywords::TRAMPLE,
            Keywords::INDESTRUCTIBLE,
        ] {
            assert!(!attacking.keywords.contains(keyword));
        }
    }
}

#[test]
fn bury_in_books_uses_the_attack_discount_and_leaves_the_previous_top_card_above_its_target() {
    let p = Player::P1;
    for attacking in [false, true] {
        let mut game = scenario(p);
        let creature = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let top = put(&mut game, p, "Mountain", Zone::Library);
        let spell = put(&mut game, p, "Bury in Books", Zone::Hand);
        let draw = put(&mut game, p, "Quick Study", Zone::Hand);
        let lands = (0..8)
            .map(|_| put(&mut game, p, "Island", Zone::Battlefield))
            .collect::<Vec<_>>();
        if attacking {
            declare(&mut game, &[creature]);
            for land in lands {
                act(&mut game, Action::TapMana { card: land });
            }
        }
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, target(creature));
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        if !attacking {
            reject(
                &mut game,
                Action::PayCosts {
                    payment: [0, 3, 0, 0, 0, 0],
                },
            );
        }
        act(
            &mut game,
            Action::PayCosts {
                payment: [0, if attacking { 3 } else { 5 }, 0, 0, 0, 0],
            },
        );
        settle(&mut game);
        cast(&mut game, draw, None);
        settle(&mut game);
        assert_eq!(visible(&game, p, top).zone, Zone::Hand);
        assert_eq!(visible(&game, p, creature).zone, Zone::Hand);
        assert_eq!(game.observe(p).players[p.index()].cards_drawn_this_turn, 2);
    }
}

#[test]
fn the_eighth_land_opens_kelpie_and_runner_while_wormhole_targets_one_other_attacker() {
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    for _ in 0..6 {
        put(&mut root, p, "Island", Zone::Battlefield);
    }
    let our_land = put(&mut root, p, "Island", Zone::Battlefield);
    let foreign_land = put(&mut root, q, "Forest", Zone::Battlefield);
    let eighth = put(&mut root, p, "Swamp", Zone::Hand);
    let kelpie = put(&mut root, p, "Kelpie Guide", Zone::Battlefield);
    let runner = put(&mut root, p, "Vortex Runner", Zone::Battlefield);
    let serpent = put(&mut root, p, "Wormhole Serpent", Zone::Battlefield);
    let bear = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let average = put(&mut root, p, "Goblin Piker", Zone::Battlefield);
    let blocker = put(&mut root, q, "Hill Giant", Zone::Battlefield);
    reject(&mut root, activate(kelpie, 1));
    let mut untap = root.clone();
    act(&mut untap, Action::TapMana { card: our_land });
    act(&mut untap, activate(kelpie, 0));
    for id in [kelpie, foreign_land] {
        reject(&mut untap, target(id));
    }
    act(&mut untap, target(our_land));
    finish_if_asked(&mut untap);
    settle(&mut untap);
    assert!(!visible(&untap, p, our_land).tapped);
    assert!(visible(&untap, p, kelpie).tapped);
    for hit_eight in [false, true] {
        let mut game = root.clone();
        if hit_eight {
            act(&mut game, Action::PlayLand { card: eighth });
            act(&mut game, activate(kelpie, 1));
            act(&mut game, target(foreign_land));
            finish_if_asked(&mut game);
            settle(&mut game);
            assert!(visible(&game, p, foreign_land).tapped);
        }
        assert_eq!(
            (
                visible(&game, p, runner).power,
                visible(&game, p, runner).toughness
            ),
            (if hit_eight { 3 } else { 2 }, 3)
        );
        act(&mut game, activate(serpent, 0));
        act(&mut game, target(bear));
        finish_targets(&mut game);
        settle(&mut game);
        assert!(!visible(&game, p, serpent).tapped);
        declare(&mut game, &[runner, bear, average]);
        let ordinary_block = Action::Block {
            blocker,
            attacker: average,
        };
        reach(&mut game, &ordinary_block);
        reject(
            &mut game,
            Action::Block {
                blocker,
                attacker: bear,
            },
        );
        let runner_block = Action::Block {
            blocker,
            attacker: runner,
        };
        if hit_eight {
            reject(&mut game, runner_block);
        } else {
            act(&mut game, runner_block);
        }
    }
}

#[test]
fn every_countered_attacker_drains_and_every_separate_blocker_loses_one_life() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let poet = put(&mut game, p, "Arrogant Poet", Zone::Battlefield);
    let other = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let ink = put(&mut game, p, "Tenured Inkcaster", Zone::Hand);
    let onslaught = put(&mut game, p, "Mage Hunters' Onslaught", Zone::Hand);
    let victim = put(&mut game, q, "Grizzly Bears", Zone::Battlefield);
    let air = put(&mut game, q, "Serra Angel", Zone::Battlefield);
    let ground = put(&mut game, q, "Hill Giant", Zone::Battlefield);
    game.add_counter(other, CounterKind::PlusOne, 1);
    cast(&mut game, ink, None);
    reach(&mut game, &target(poet));
    act(&mut game, target(poet));
    finish_if_asked(&mut game);
    settle(&mut game);
    assert_eq!(
        visible(&game, p, poet).counters.get(CounterKind::PlusOne),
        1
    );
    cast(&mut game, onslaught, Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(visible(&game, q, victim).zone, Zone::Graveyard);
    declare(&mut game, &[poet, other]);
    for _ in 0..24 {
        if game.legal_actions().contains(&Action::PayResolutionLife) {
            break;
        }
        choose(&mut game, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. })
        });
    }
    for pay_life in [true, false] {
        let mut branch = game.clone();
        act(
            &mut branch,
            if pay_life {
                Action::PayResolutionLife
            } else {
                Action::DeclineResolutionLife
            },
        );
        let block = Action::Block {
            blocker: air,
            attacker: poet,
        };
        reach(&mut branch, &block);
        assert_eq!(
            visible(&branch, p, poet)
                .keywords
                .contains(Keywords::FLYING),
            pay_life
        );
        assert_eq!(branch.observe(p).players[q.index()].life, 18);
        assert_eq!(
            branch.observe(p).players[p.index()].life,
            if pay_life { 20 } else { 22 }
        );
        act(&mut branch, block);
        act(
            &mut branch,
            Action::Block {
                blocker: ground,
                attacker: other,
            },
        );
        act(&mut branch, Action::FinishBlockers);
        resolve_triggers(&mut branch, p);
        assert_eq!(branch.observe(p).players[q.index()].life, 16);
    }
}

#[test]
fn the_two_ward_prices_distinguish_mana_from_life_and_counter_only_the_related_spell() {
    let p = Player::P0;
    for name in ["Waterfall Aerialist", "Sedgemoor Witch"] {
        let mut game = scenario(p);
        let holder = put(&mut game, p.other(), name, Zone::Battlefield);
        let first = put(&mut game, p, "Unsummon", Zone::Hand);
        let flying = name == "Waterfall Aerialist";
        assert_eq!(
            visible(&game, p, holder)
                .keywords
                .contains(Keywords::FLYING),
            flying
        );
        cast(&mut game, first, Some(Target::Card(holder)));
        passes(&mut game);
        let mut paid = game.clone();
        if flying {
            assert_eq!(game.observe(p).resolution_payment.unwrap().cost.generic, 2);
            act(&mut game, Action::DeclineResolutionMana);
            choose(&mut paid, |a| matches!(a, Action::PayResolutionMana { .. }));
        } else {
            act(&mut game, Action::DeclineResolutionLife);
            act(&mut paid, Action::PayResolutionLife);
        }
        settle(&mut game);
        settle(&mut paid);
        assert_eq!(visible(&game, p, holder).zone, Zone::Battlefield);
        assert_eq!(visible(&paid, p.other(), holder).zone, Zone::Hand);
        assert_eq!(
            paid.observe(p).players[p.index()].life,
            if flying { 20 } else { 17 }
        );
    }
}
