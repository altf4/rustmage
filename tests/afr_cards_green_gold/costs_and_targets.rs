use super::interoperability::{apply_observed, finish_resolution, take};
use super::observed::*;
use crate::support::{announce, cast, put, reject, scenario, stats};
use rustmage_core::{CardName, cards::*, engine::*};

fn observed_creature(game: &Game, viewer: Player, id: CardId) -> (i128, i128, i128) {
    let view = game.observe(viewer);
    let card = view
        .objects
        .iter()
        .find(|card| card.id == id && card.zone == Zone::Battlefield)
        .expect("the creature survives on the battlefield");
    (card.power, card.toughness, card.damage)
}

#[test]
fn an_aura_on_the_other_players_land_ventures_for_its_caster_and_grants_mana_to_the_land() {
    let p = Player::P1;
    let mut g = scenario(p);
    let land = put(&mut g, p.other(), "Island", Zone::Battlefield);
    let aura = staged(&mut g, p, 8603, Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(land)));
    let dungeon = Card::from_catalogue_id(8694);
    let choose = Action::ChooseDungeon { dungeon };
    reach_action(&mut g, choose.clone());
    assert!(g.observe(p.other()).dungeon_choice.is_none());
    take(&mut g, choose);
    finish_resolution(&mut g);
    let state = g.observe(p).dungeons.unwrap();
    assert_eq!(state[p.index()].current.unwrap().dungeon, dungeon);
    assert!(state[p.other().index()].current.is_none());
    let tap = Action::TapGrantedMana {
        card: land,
        grantor: g.object_ref(aura),
        production: [0, 0, 0, 0, 2, 0],
    };
    reject(&mut g, tap.clone());
    for removed in [false, true] {
        let mut branch = g.clone();
        if removed {
            let removal = put(&mut branch, p, "Disenchant", Zone::Hand);
            cast(&mut branch, removal, Some(Target::Card(aura)));
            finish_resolution(&mut branch);
        }
        take(&mut branch, Action::Pass);
        let mana = branch.observe(p.other()).players[p.other().index()].mana;
        if removed {
            reject(&mut branch, tap.clone());
            take(&mut branch, Action::TapMana { card: land });
            assert_eq!(
                branch.observe(p.other()).players[p.other().index()].mana[1],
                mana[1] + 1
            );
        } else {
            take(&mut branch, tap.clone());
            assert_eq!(
                branch.observe(p.other()).players[p.other().index()].mana[4],
                mana[4] + 2
            );
        }
        assert!(branch.object_view(land).tapped);
    }
}

#[test]
fn delayed_destruction_tracks_the_damaged_enemy_through_the_turn_after_the_dragon_leaves() {
    let p = Player::P0;
    let mut g = scenario(p);
    let dragon = staged(&mut g, p, 8606, Zone::Hand);
    cast(&mut g, dragon, None);
    finish_resolution(&mut g);
    assert!(g.object_view(dragon).keywords.contains(Keywords::FLYING));
    let bounce = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, bounce, Some(Target::Card(dragon)));
    finish_resolution(&mut g);
    assert_eq!(g.object_view(dragon).zone, Zone::Hand);
    let own = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    for (target, blink) in [(own, false), (enemy, false), (enemy, true)] {
        let mut branch = g.clone();
        let hit = put(&mut branch, p, "Shock", Zone::Hand);
        cast(&mut branch, hit, Some(Target::Card(target)));
        pass_pair(&mut branch);
        assert_eq!(branch.object_view(target).damage, 2);
        assert_eq!(branch.observe(p).stack.len(), usize::from(target == enemy));
        if blink {
            take(&mut branch, Action::Pass);
            let rescue = put(&mut branch, p.other(), "Scrollshift", Zone::Hand);
            cast(&mut branch, rescue, Some(Target::Card(target)));
        }
        finish_resolution(&mut branch);
        assert_eq!(
            branch.object_view(target).zone,
            if target == enemy && !blink {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        if blink {
            assert_ne!(branch.object_ref(target), g.object_ref(target));
        }
    }
    let next = g.state.turn + 1;
    reach(&mut g, |v| v.turn == next && v.step == Step::Main1);
    g.state.players[p.other().index()].mana[3] = 1;
    let hit = put(&mut g, p.other(), "Shock", Zone::Hand);
    cast(&mut g, hit, Some(Target::Card(enemy)));
    finish_resolution(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Battlefield);
    assert_eq!(g.object_view(enemy).damage, 2);
}

#[test]
fn the_mark_prices_the_enemy_target_and_resolves_through_a_counterspell() {
    let p = Player::P1;
    let mut g = scenario(p);
    let friendly = put(&mut g, p, "Spectral Sailor", Zone::Battlefield);
    let ordinary = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let two_toughness = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let walker = put(
        &mut g,
        p.other(),
        "Jace, the Perfected Mind",
        Zone::Battlefield,
    );
    g.set_counters(walker, Counters::of(CounterKind::Loyalty, 5));
    let mark = staged(&mut g, p, 8608, Zone::Hand);
    for (enemy, amount) in [(ordinary, 4), (two_toughness, 4), (walker, 1)] {
        let mut branch = g.clone();
        branch.state.players[p.index()].mana = [0, 0, 0, 0, 1, 3];
        take(&mut branch, Action::AnnounceCast { card: mark });
        reject(&mut branch, target(enemy));
        take(&mut branch, target(friendly));
        reject(&mut branch, target(friendly));
        take(&mut branch, target(enemy));
        if branch.legal_actions().contains(&Action::FinishTargets) {
            take(&mut branch, Action::FinishTargets);
        }
        let paid = [0, 0, 0, 0, 1, amount - 1];
        take(&mut branch, Action::PayCosts { payment: paid });
        assert_eq!(
            branch
                .observe(p.other())
                .stack
                .last()
                .unwrap()
                .cast
                .unwrap()
                .payment,
            paid
        );
        take(&mut branch, Action::Pass);
        let counter = put(&mut branch, p.other(), "Negate", Zone::Hand);
        cast(&mut branch, counter, Some(Target::Spell(mark)));
        finish_resolution(&mut branch);
        assert_eq!(observed_creature(&branch, p, friendly), (2, 2, 0));
        if enemy == walker {
            assert_eq!(branch.counter_count(walker, CounterKind::Loyalty), 3);
        } else if enemy == two_toughness {
            assert_eq!(branch.object_view(enemy).zone, Zone::Graveyard);
        } else {
            assert_eq!(observed_creature(&branch, p.other(), enemy), (3, 3, 2));
        }
    }
    for absent in [friendly, ordinary] {
        let mut branch = g.clone();
        announce(
            &mut branch,
            mark,
            &[Target::Card(friendly), Target::Card(ordinary)],
        );
        let bounce = put(&mut branch, p, "Unsummon", Zone::Hand);
        cast(&mut branch, bounce, Some(Target::Card(absent)));
        finish_resolution(&mut branch);
        assert_eq!(branch.object_view(absent).zone, Zone::Hand);
        if absent == ordinary {
            assert_eq!(observed_creature(&branch, p, friendly), (2, 2, 0));
        } else {
            assert_eq!(observed_creature(&branch, p.other(), ordinary), (3, 3, 0));
        }
    }
}

#[test]
fn the_bard_chooses_its_outcome_on_entry_and_only_the_buff_requires_the_same_target() {
    let p = Player::P0;
    let mut root = scenario(p);
    let enemy = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    let bard = staged(&mut root, p, 8609, Zone::Hand);
    cast(&mut root, bard, None);
    assert_eq!(root.observe(p).stack.last().unwrap().mode, None);
    reach_action(&mut root, Action::ChooseMode { mode: 0 });
    assert_eq!(root.object_view(bard).zone, Zone::Battlefield);
    assert!(
        root.legal_actions()
            .contains(&Action::ChooseMode { mode: 1 })
    );
    let mut life = root.clone();
    take(&mut life, Action::ChooseMode { mode: 1 });
    finish_resolution(&mut life);
    assert_eq!(life.observe(p).players[p.index()].life, 23);
    assert_eq!(stats(&life, enemy), (3, 3));
    take(&mut root, Action::ChooseMode { mode: 0 });
    take(&mut root, target(enemy));
    for blink in [false, true] {
        let mut g = root.clone();
        if blink {
            take(&mut g, Action::Pass);
            let rescue = put(&mut g, p.other(), "Scrollshift", Zone::Hand);
            cast(&mut g, rescue, Some(Target::Card(enemy)));
        }
        finish_resolution(&mut g);
        assert_eq!(stats(&g, enemy), if blink { (3, 3) } else { (5, 5) });
        assert_eq!(g.observe(p).players[p.index()].life, 20);
    }
}

pub(super) fn check_ward(g: &mut Game, owner: Player, permanent: CardId, amount: u32) {
    // Start with the owner's priority. The opposing spell can legally target the permanent.
    take(g, Action::Pass);
    let shock = put(g, owner.other(), "Shock", Zone::Hand);
    g.state.players[owner.other().index()].mana = [0, 0, 0, 1, 0, amount];
    cast(g, shock, Some(Target::Card(permanent)));
    let choice = reach(g, |v| v.actions.contains(&Action::DeclineResolutionMana));
    let payer = owner.other();
    assert_eq!(choice.viewer, payer);
    assert_eq!(choice.resolution_payment.unwrap().cost.generic, amount);
    let before = g.object_view(permanent).damage;
    for pays in [false, true] {
        let mut branch = g.clone();
        if pays {
            let mut mana = [0; 6];
            mana[5] = amount;
            take(&mut branch, Action::PayResolutionMana { payment: mana });
        } else {
            take(&mut branch, Action::DeclineResolutionMana);
        }
        finish_resolution(&mut branch);
        assert_eq!(
            branch.object_view(permanent).damage,
            before + if pays { 2 } else { 0 }
        );
        assert_eq!(
            branch.observe(payer).players[payer.index()].mana[5],
            if pays { 0 } else { amount }
        );
    }
}

#[test]
fn the_worms_single_death_discount_is_flat_and_ward_offers_an_exact_independent_payment() {
    let p = Player::P1;
    for deaths in 0..=2 {
        let mut g = scenario(p);
        let worm = staged(&mut g, p, 8620, Zone::Hand);
        for side in [p.other(), p].into_iter().take(deaths) {
            let victim = put(&mut g, side, "Llanowar Elves", Zone::Battlefield);
            let shock = put(&mut g, p, "Shock", Zone::Hand);
            cast(&mut g, shock, Some(Target::Card(victim)));
            finish_resolution(&mut g);
            assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
        }
        let amount = if deaths == 0 { 5 } else { 3 };
        g.state.players[p.index()].mana = [0, 0, 0, 0, 2, amount - 1];
        reject(&mut g, Action::AnnounceCast { card: worm });
        g.state.players[p.index()].mana[5] += 1;
        cast(&mut g, worm, None);
        assert_eq!(
            g.observe(p.other())
                .stack
                .last()
                .unwrap()
                .cast
                .unwrap()
                .payment,
            [0, 0, 0, 0, 2, amount]
        );
        finish_resolution(&mut g);
        if deaths == 1 {
            check_ward(&mut g, p, worm, 2);
        }
    }
}

#[test]
fn actual_treasure_units_buff_only_the_dealer_before_the_hunt_deals_damage() {
    let p = Player::P0;
    for units in 0_u32..=2 {
        let mut g = scenario(p);
        let first = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut g, p.other(), "Shivan Dragon", Zone::Battlefield);
        let hunt = staged(&mut g, p, 8624, Zone::Hand);
        g.state.players[p.index()].mana = [0, 0, 0, 0, 3 - units, 0];
        for _ in 0..units {
            let treasure = put(&mut g, p, "Buried Treasure", Zone::Battlefield);
            let view = g.observe(p);
            let i = view.actions.iter().position(|a| matches!(a, Action::ActivateMana {card,production:[0,0,0,0,1,0],..} if *card==treasure)).unwrap();
            apply_observed(&mut g, &view, i);
            assert_eq!(g.object_view(treasure).zone, Zone::Graveyard);
        }
        let mut threshold = g.clone();
        let angel = put(&mut threshold, p.other(), "Serra Angel", Zone::Battlefield);
        announce(
            &mut threshold,
            hunt,
            &[Target::Card(first), Target::Card(angel)],
        );
        finish_resolution(&mut threshold);
        if units == 2 {
            assert_eq!(threshold.object_view(angel).zone, Zone::Graveyard);
        } else {
            assert_eq!(
                observed_creature(&threshold, p.other(), angel),
                (4, 4, 2 + i128::from(units))
            );
        }
        announce(&mut g, hunt, &[Target::Card(first), Target::Card(enemy)]);
        let receipt = g.observe(p.other()).stack.last().unwrap().cast.unwrap();
        assert_eq!(receipt.treasure_mana_units, u64::from(units));
        for absent in [None, Some(first), Some(enemy)] {
            let mut branch = g.clone();
            if let Some(id) = absent {
                take(&mut branch, Action::Pass);
                let bounce = put(&mut branch, p.other(), "Unsummon", Zone::Hand);
                cast(&mut branch, bounce, Some(Target::Card(id)));
            }
            finish_resolution(&mut branch);
            if let Some(id) = absent {
                assert_eq!(branch.object_view(id).zone, Zone::Hand);
            }
            if absent != Some(first) {
                assert_eq!(
                    observed_creature(&branch, p, first),
                    (2 + i128::from(units), 2, 0)
                );
            }
            if absent != Some(enemy) {
                let damage = if absent == Some(first) {
                    0
                } else {
                    2 + i128::from(units)
                };
                assert_eq!(observed_creature(&branch, p.other(), enemy), (5, 5, damage));
            }
        }
    }
}

#[test]
fn attaching_at_instant_speed_does_not_spend_bruenors_first_equip() {
    let p = Player::P0;
    for (name, color) in [
        ("Healer's Headdress", 0),
        ("Sparring Collar", 3),
        ("Horned Helm", 4),
    ] {
        let mut g = scenario(p);
        let bruenor = put(&mut g, p, "Bruenor Battlehammer", Zone::Battlefield);
        let other = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let gear = put(&mut g, p, name, Zone::Battlefield);
        let attach = Action::AnnounceActivate {
            card: gear,
            ability: 1,
            counter_payment: Counters::default(),
        };
        g.state.players[p.index()].mana = [0; 6];
        reject(&mut g, attach.clone());
        g.state.players[p.index()].mana[color] = 2;
        take(&mut g, attach);
        take(&mut g, target(other));
        pay(&mut g);
        finish_resolution(&mut g);
        assert_eq!(
            g.object_view(gear).attached_to,
            Some(g.object_ref(other)),
            "{name}"
        );
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);

        take(&mut g, activate(gear));
        let cost = g
            .observe(p)
            .cost_choices
            .iter()
            .find(|c| c.activation_route == Some(ActivationCostRoute::FirstEquipZero))
            .expect("the first equip is still free")
            .index;
        take(&mut g, Action::ChooseActivationCost { cost });
        take(&mut g, target(bruenor));
        pay(&mut g);
        finish_resolution(&mut g);
        assert_eq!(
            g.object_view(gear).attached_to,
            Some(g.object_ref(bruenor)),
            "{name}"
        );
        reject(&mut g, activate(gear));
    }
}

#[test]
fn an_equipment_can_move_its_reach_and_stats_and_only_the_first_equip_is_free() {
    let p = Player::P1;
    let mut root = scenario(p);
    let first = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut root, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    let bow = staged(&mut root, p, 8622, Zone::Battlefield);
    for with_lord in [false, true] {
        let mut g = root.clone();
        if with_lord {
            staged(&mut g, p, 8638, Zone::Battlefield);
        }
        let power = if with_lord { 6 } else { 4 };
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, if with_lord { 0 } else { 3 }];
        take(&mut g, activate(bow));
        if with_lord {
            let choices = g.observe(p).cost_choices;
            let choice = choices
                .iter()
                .find(|c| c.activation_route == Some(ActivationCostRoute::FirstEquipZero))
                .unwrap();
            take(&mut g, Action::ChooseActivationCost { cost: choice.index });
        }
        reject(&mut g, target(enemy));
        take(&mut g, target(first));
        pay(&mut g);
        finish_resolution(&mut g);
        assert_eq!(stats(&g, first), (power, 3));
        assert_eq!(stats(&g, second), (2, 2));
        assert!(g.object_view(first).keywords.contains(Keywords::REACH));
        assert_eq!(g.object_view(bow).attached_to, Some(g.object_ref(first)));
        assert_eq!(g.observe(p).players[p.index()].mana, [0; 6]);
        reject(&mut g, activate(bow));
        g.state.players[p.index()].mana[5] = 3;
        take(&mut g, activate(bow));
        take(&mut g, target(second));
        pay(&mut g);
        finish_resolution(&mut g);
        assert_eq!(stats(&g, first), (2, 2));
        assert_eq!(stats(&g, second), (power, 3));
        assert!(!g.object_view(first).keywords.contains(Keywords::REACH));
        assert!(g.object_view(second).keywords.contains(Keywords::REACH));
        assert_eq!(g.object_view(bow).attached_to, Some(g.object_ref(second)));
        assert_eq!(g.observe(p).players[p.index()].mana, [0; 6]);
    }
}

#[test]
fn bruenors_first_equip_still_pays_a_separate_activation_tax() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bruenor = put(&mut game, player, "Bruenor Battlehammer", Zone::Battlefield);
    let gear = put(&mut game, player, "Inventor's Goggles", Zone::Battlefield);
    let peacekeeper = put(
        &mut game,
        player.other(),
        "Anointed Peacekeeper",
        Zone::Battlefield,
    );
    game.set_entry_value(
        game.object_ref(peacekeeper),
        EntryChoiceValue::CardName(CardName::from_name("Inventor's Goggles").unwrap()),
    );

    game.state.players[player.index()].mana = [0; 6];
    reject(&mut game, activate(gear));
    game.state.players[player.index()].mana[5] = 2;
    take(&mut game, activate(gear));
    let waiver = game
        .observe(player)
        .cost_choices
        .into_iter()
        .find(|choice| choice.activation_route == Some(ActivationCostRoute::FirstEquipZero))
        .unwrap();
    assert_eq!(waiver.cost.generic, 2);
    take(
        &mut game,
        Action::ChooseActivationCost { cost: waiver.index },
    );
    take(&mut game, target(bruenor));
    pay(&mut game);
    finish_resolution(&mut game);
    assert_eq!(
        game.object_view(gear).attached_to,
        Some(game.object_ref(bruenor))
    );
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}
