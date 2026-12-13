use crate::support::*;
use rustmage_core::rng::Rng;
use rustmage_core::{cards::*, engine::*};

fn activate(g: &mut Game, id: CardId, slot: u16, target: Option<CardId>) {
    act(
        g,
        Action::AnnounceActivate {
            card: id,
            ability: slot,
            counter_payment: Counters::default(),
        },
    );
    if let Some(id) = target {
        act(
            g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    pay(g);
}
fn pass(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
#[test]
fn each_animating_land_enters_by_its_owners_other_lands_and_keeps_its_mana_ability() {
    for (name, color, t, power, toughness, kw, price) in [
        (
            "Cave of the Frost Dragon",
            0,
            "Dragon",
            3,
            4,
            Keywords::FLYING,
            5,
        ),
        ("Hall of Storm Giants", 1, "Giant", 7, 7, Keywords::NONE, 6),
        (
            "Hive of the Eye Tyrant",
            2,
            "Beholder",
            3,
            3,
            Keywords::MENACE,
            4,
        ),
        ("Den of the Bugbear", 3, "Goblin", 3, 2, Keywords::NONE, 4),
        ("Lair of the Hydra", 4, "Hydra", 2, 2, Keywords::NONE, 3),
    ] {
        for count in 0..=2 {
            let p = Player::P1;
            let mut g = scenario(p);
            for _ in 0..count {
                put(&mut g, p, "Forest", Zone::Battlefield);
            }
            for _ in 0..2 {
                put(&mut g, p.other(), "Island", Zone::Battlefield);
            }
            let land = put(&mut g, p, name, Zone::Hand);
            act(&mut g, Action::PlayLand { card: land });
            assert_eq!(g.object_view(land).tapped, count >= 2);
            g.untap_objects(&[land], untap_rules::UntapCause::Effect);
            g.state.players[p.index()].mana = [0; 6];
            g.state.players[p.index()].mana[color] = 1;
            g.state.players[p.index()].mana[5] = price - 1;
            let mut bank = g.clone();
            let mut production = [0; 6];
            production[color] = 1;
            let mana = Action::ActivateMana {
                card: land,
                ability: 0,
                payment: [0; 6],
                counter_payment: Counters::default(),
                production,
            };
            act(&mut bank, mana);
            assert_eq!(bank.state.players[p.index()].mana[color], 2);
            act(
                &mut g,
                Action::AnnounceActivate {
                    card: land,
                    ability: 1,
                    counter_payment: Counters::default(),
                },
            );
            if color == 4 {
                act(&mut g, Action::ChooseX { value: 2 });
            }
            pay(&mut g);
            settle(&mut g);
            let v = g.object_view(land);
            assert_eq!(v.kinds & 3, 3);
            assert!(v.has_subtype(t));
            assert_eq!(v.colors, 1 << color);
            assert!(v.keywords.contains(kw));
            assert_eq!(stats(&g, land), (power, toughness));
            assert_eq!(g.state.players[p.index()].mana, [0; 6]);
            g.finish_cleanup();
            assert!(!g.is_creature(land));
        }
    }
}
#[test]
fn dungeon_descent_requires_four_mana_and_a_different_untapped_legendary_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Dungeon Descent", Zone::Hand);
    act(&mut g, Action::PlayLand { card: land });
    assert!(g.object_view(land).tapped);
    g.untap_objects(&[land], untap_rules::UntapCause::Effect);
    let start = Action::AnnounceActivate {
        card: land,
        ability: 1,
        counter_payment: Counters::default(),
    };
    put(&mut g, p, "Bear Cub", Zone::Battlefield);
    put(&mut g, p.other(), "Fynn, the Fangbearer", Zone::Battlefield);
    reject(&mut g, start.clone());
    let helper = put(&mut g, p, "Fynn, the Fangbearer", Zone::Battlefield);
    g.state.objects[helper as usize].summoning_sick = true;
    g.state.step = Step::End;
    reject(&mut g, start.clone());
    g.state.step = Step::Main1;
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
    act(&mut g, start);
    for _ in 0..12 {
        if g.state.announcing.is_none() {
            break;
        }
        let action = g
            .legal_actions()
            .into_iter()
            .find(|a| match a {
                Action::ChooseAdditionalCost { object } => object.card == helper,
                Action::PayCosts { .. }
                | Action::FinishAdditionalCostGroup
                | Action::ChooseCastCost { .. } => true,
                _ => false,
            })
            .unwrap();
        act(&mut g, action);
    }
    assert!(g.object_view(land).tapped && g.object_view(helper).tapped);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    pass(&mut g);
    act(
        &mut g,
        Action::ChooseDungeon {
            dungeon: Card::from_catalogue_id(8693),
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 21);
}
#[test]
fn treasure_vault_pays_double_x_and_mimic_can_fund_a_spell_after_animation() {
    let p = Player::P0;
    for x in [0, 3] {
        let mut g = scenario(p);
        let land = put(&mut g, p, "Treasure Vault", Zone::Battlefield);
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2 * x];
        act(
            &mut g,
            Action::AnnounceActivate {
                card: land,
                ability: 1,
                counter_payment: Counters::default(),
            },
        );
        reject(&mut g, Action::ChooseX { value: x + 1 });
        act(&mut g, Action::ChooseX { value: x });
        pay(&mut g);
        assert_eq!(g.object_view(land).zone, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(
            g.controlled_token_ids(p)
                .filter(|&id| g.has_subtype(id, "Treasure"))
                .count(),
            x as usize
        );
    }
    let mut g = scenario(p);
    let mimic = put(&mut g, p, "Mimic", Zone::Battlefield);
    activate(&mut g, mimic, 1, None);
    settle(&mut g);
    assert_eq!(stats(&g, mimic), (3, 3));
    assert!(g.has_subtype(mimic, "Treasure") && g.has_subtype(mimic, "Shapeshifter"));
    let mut expires = g.clone();
    expires.finish_cleanup();
    assert!(!expires.is_creature(mimic) && expires.has_subtype(mimic, "Treasure"));
    g.state.players[p.index()].mana = [0; 6];
    let spell = put(&mut g, p, "Opt", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    choose(
        &mut g,
        |a| matches!(a,Action::ActivateMana{card,production,..} if *card==mimic && *production==[0,1,0,0,0,0]),
    );
    pay(&mut g);
    assert_eq!(g.object_view(mimic).zone, Zone::Graveyard);
    assert_eq!(g.object_view(spell).zone, Zone::Stack);
}
#[test]
fn mimic_replaces_the_earlier_dragon_type_and_keeps_treasure_and_flying() {
    let player = Player::P0;
    let mut game = scenario(player);
    let mimic = put(&mut game, player, "Mimic", Zone::Battlefield);
    let polymorph = put(&mut game, player, "Mordenkainen's Polymorph", Zone::Hand);

    activate(&mut game, mimic, 1, None);
    settle(&mut game);
    cast(&mut game, polymorph, Some(Target::Card(mimic)));
    settle(&mut game);
    assert!(game.has_subtype(mimic, "Dragon"));
    assert!(!game.has_subtype(mimic, "Shapeshifter"));
    assert_eq!(stats(&game, mimic), (4, 4));

    activate(&mut game, mimic, 1, None);
    settle(&mut game);
    assert_eq!(stats(&game, mimic), (3, 3));
    assert!(game.has_subtype(mimic, "Shapeshifter"));
    assert!(!game.has_subtype(mimic, "Dragon"));
    assert!(game.has_subtype(mimic, "Treasure"));
    assert!(game.object_view(mimic).keywords.contains(Keywords::FLYING));
}

#[test]
fn gear_checks_equip_prices_attachment_ward_and_the_once_per_turn_limit() {
    let p = Player::P0;
    for (name, price, delta) in [
        ("Greataxe", 5, (4, 0)),
        ("Leather Armor", 0, (0, 1)),
        ("Spare Dagger", 1, (1, 0)),
    ] {
        let mut g = scenario(p);
        let gear = put(&mut g, p, name, Zone::Battlefield);
        let bearer = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, price];
        activate(&mut g, gear, 0, Some(bearer));
        settle(&mut g);
        assert_eq!(stats(&g, bearer), (2 + delta.0, 2 + delta.1));
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        if name == "Leather Armor" {
            reject(
                &mut g,
                Action::AnnounceActivate {
                    card: gear,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
            act(&mut g, Action::Pass);
            let bounce = put(&mut g, p.other(), "Unsummon", Zone::Hand);
            cast(&mut g, bounce, Some(Target::Card(bearer)));
            assert_eq!(g.state.stack.len(), 2);
            pass(&mut g);
            assert_eq!(
                g.observe(p.other())
                    .resolution_payment
                    .unwrap()
                    .cost
                    .generic,
                1
            );
            act(&mut g, Action::DeclineResolutionMana);
            settle(&mut g);
            assert!(g.on_battlefield(bearer));
        }
    }
}
#[test]
fn rope_checks_the_wall_restriction_normal_untap_and_sorcery_venture() {
    let p = Player::P1;
    let mut g = scenario(p);
    let rope = put(&mut g, p, "Fifty Feet of Rope", Zone::Battlefield);
    let wall = put(&mut g, p.other(), "Academy Wall", Zone::Battlefield);
    let nonwall = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: rope,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(nonwall),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(wall),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert!(g.combat_restricted(wall, false));
    g.finish_cleanup();
    assert!(!g.combat_restricted(wall, false));
    let mut g = scenario(p);
    let rope = put(&mut g, p, "Fifty Feet of Rope", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.tap_objects(&[enemy]);
    activate(&mut g, rope, 1, Some(enemy));
    settle(&mut g);
    g.finish_cleanup();
    assert!(g.object_view(enemy).tapped);
    g.untap_objects(&[enemy], untap_rules::UntapCause::Effect);
    assert!(!g.object_view(enemy).tapped);
    let mut g = scenario(p);
    let rope = put(&mut g, p, "Fifty Feet of Rope", Zone::Battlefield);
    g.state.step = Step::End;
    reject(
        &mut g,
        Action::AnnounceActivate {
            card: rope,
            ability: 2,
            counter_payment: Counters::default(),
        },
    );
    g.state.step = Step::Main1;
    activate(&mut g, rope, 2, None);
    pass(&mut g);
    act(
        &mut g,
        Action::ChooseDungeon {
            dungeon: Card::from_catalogue_id(8695),
        },
    );
    settle(&mut g);
    assert!(g.state.players.iter().all(|pl| pl.life == 19));
}
#[test]
fn eye_bag_pit_and_chest_resolve_their_printed_resource_changes() {
    let p = Player::P0;
    let mut g = scenario(p);
    let eye = put(&mut g, p, "Eye of Vecna", Zone::Hand);
    cast(&mut g, eye, None);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
    assert_eq!(g.state.players[p.index()].life, 18);
    g.begin_step(Step::Upkeep);
    g.give_priority();
    g.prepare_triggers();
    pass(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.hand_count(p), 1);
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
    assert_eq!(g.state.players[p.index()].life, 16);
    let mut g = scenario(p);
    let bag = put(&mut g, p, "Bag of Holding", Zone::Battlefield);
    let discard = put(&mut g, p, "Island", Zone::Hand);
    activate(&mut g, bag, 0, None);
    pass(&mut g);
    act(&mut g, Action::Discard { card: discard });
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
    assert_eq!(g.object_view(discard).zone, Zone::Exile);
    for (seed, treasures) in [(7, 0), (4, 1)] {
        let mut g = scenario(p);
        let trap = put(&mut g, p, "Spiked Pit Trap", Zone::Hand);
        g.state.step = Step::End;
        cast(&mut g, trap, None);
        settle(&mut g);
        let foe = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
        activate(&mut g, trap, 0, Some(foe));
        assert_eq!(g.object_view(trap).zone, Zone::Graveyard);
        g.state.rng = Rng(seed);
        settle(&mut g);
        assert_eq!(g.object_view(foe).damage, 5);
        assert_eq!(g.controlled_token_ids(p).count(), treasures);
    }
    for (seed, life, hand, treasures) in [(29, 17, 0, 0), (7, 20, 0, 5), (4, 23, 3, 0)] {
        let mut g = scenario(p);
        let chest = put(&mut g, p, "Treasure Chest", Zone::Battlefield);
        g.state.rng = Rng(seed);
        activate(&mut g, chest, 0, None);
        settle(&mut g);
        assert_eq!(
            (
                g.state.players[p.index()].life,
                g.hand_count(p),
                g.controlled_token_ids(p).count()
            ),
            (life, hand, treasures)
        );
    }
}

#[test]
fn hand_of_vecna_can_equip_for_hand_size_in_life_or_two_generic_mana() {
    for player in [Player::P0, Player::P1] {
        let mut g = scenario(player);
        let hand = put(&mut g, player, "Hand of Vecna", Zone::Battlefield);
        let bearer = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut g, player.other(), "Grizzly Bears", Zone::Battlefield);
        for name in ["Plains", "Island", "Forest"] {
            put(&mut g, player, name, Zone::Hand);
        }
        g.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
        for (ability, expected_life, expected_mana) in [(0, 17, 2), (1, 20, 0)] {
            let mut branch = g.clone();
            act(
                &mut branch,
                Action::AnnounceActivate {
                    card: hand,
                    ability,
                    counter_payment: Counters::default(),
                },
            );
            reject(
                &mut branch,
                Action::ChooseTarget {
                    target: Target::Card(enemy),
                },
            );
            act(
                &mut branch,
                Action::ChooseTarget {
                    target: Target::Card(bearer),
                },
            );
            pay(&mut branch);
            if ability == 0 {
                let view = branch.observe(player);
                let costs = view.cast_costs.as_ref().unwrap();
                let life = costs
                    .clauses
                    .iter()
                    .position(|row| !row.paid && row.clause == CastCostClause::Life(3))
                    .unwrap() as u16;
                assert!(
                    view.actions
                        .contains(&Action::ChooseCastCost { clause: life })
                );
                assert_eq!(view.players[player.index()].life, 20);
                act(&mut branch, Action::ChooseCastCost { clause: life });
            }
            assert_eq!(branch.state.players[player.index()].life, expected_life);
            assert_eq!(branch.state.players[player.index()].mana[5], expected_mana);
            assert_eq!(branch.object_view(hand).attached_to, None);
            settle(&mut branch);
            assert_eq!(
                branch.object_view(hand).attached_to,
                Some(branch.object_ref(bearer))
            );
        }
        g.state.players[player.index()].life = 2;
        reject(
            &mut g,
            Action::AnnounceActivate {
                card: hand,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
    }
}
#[test]
fn iron_golem_attacks_with_vigilance_and_cannot_omit_an_available_block() {
    let p = Player::P1;
    let mut g = scenario(p);
    let golem = put(&mut g, p, "Iron Golem", Zone::Battlefield);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: golem });
    act(&mut g, Action::FinishAttackers);
    assert!(!g.object_view(golem).tapped);
    let mut g = scenario(p.other());
    let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let golem = put(&mut g, p, "Iron Golem", Zone::Battlefield);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: foe });
    act(&mut g, Action::FinishAttackers);
    pass(&mut g);
    reject(&mut g, Action::FinishBlockers);
    act(
        &mut g,
        Action::Block {
            blocker: golem,
            attacker: foe,
        },
    );
    act(&mut g, Action::FinishBlockers);
}
