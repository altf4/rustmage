use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};
const P: Player = Player::P0;
const STORAGE: CounterKind = CounterKind::Storage;
const LAND: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::tap(&[
        Instruction::SourceCounterCost { kind: STORAGE },
        Instruction::AddManaScaled {
            players: PlayerSet::Controller,
            unit: ManaUnit::Combination,
            amount: AmountValue::PaidSourceCounterQuantity(STORAGE),
            quality: &ManaQuality::restricted(ManaRestriction::SubtypeSpellOrActivation("Dragon")),
        },
    ])],
    ..CardRules::EMPTY
};
fn game_with_land(n: u64) -> (Game, CardId) {
    let mut g = scenario(P);
    let land = put(&mut g, P, "Rogue's Passage", Zone::Battlefield);
    g.state.players[0].mana = [0; 6];
    if n > 0 {
        g.add_counter(land, STORAGE, n);
    }
    (g, land)
}
fn tap(card: CardId, n: u64, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        counter_payment: Counters::of(STORAGE, n),
        payment: [0; 6],
        production,
    }
}
fn start(card: CardId) -> Action {
    Action::AnnounceMana {
        card,
        ability: 0,
        counter_payment: Counters::default(),
        production: [0; 6],
    }
}

#[test]
fn storage_allocation_is_exact_and_restricted_on_both_spells_and_activations() {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Rogue's Passage").unwrap(), &LAND)]);
    let (mut g, land) = game_with_land(3);
    let mixed = [0, 1, 0, 1, 0, 0];
    let mut zero = g.clone();
    act(&mut zero, tap(land, 0, [0; 6]));
    assert!(zero.object_view(land).tapped);
    assert_eq!(zero.counter_count(land, STORAGE), 3);
    assert_eq!(zero.state.players[0].mana, [0; 6]);
    reject(&mut g, tap(land, 1, mixed));
    reject(&mut g, tap(land, 2, [0, 1, 0, 0, 0, 1]));
    reject(&mut g, tap(land, 4, [0, 2, 0, 2, 0, 0]));
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: shock });
    act(&mut g, tap(land, 2, mixed));
    assert!(g.object_view(land).tapped);
    assert_eq!(g.state.players[0].mana, mixed);
    assert_eq!(g.counter_count(land, STORAGE), 1);
    reject(&mut g, Action::AnnounceCast { card: shock });
    let dragon = put(&mut g, P, "Sprite Dragon", Zone::Hand);
    let mut cast_game = g.clone();
    announce(&mut cast_game, dragon, &[]);
    settle(&mut cast_game);
    assert!(cast_game.on_battlefield(dragon));
    assert_eq!(cast_game.state.players[0].mana, [0; 6]);
    let shivan = put(&mut g, P, "Shivan Dragon", Zone::Battlefield);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: shivan,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, shivan), (6, 5));
    assert_eq!(g.state.players[0].mana, [0, 1, 0, 0, 0, 0]);
}

#[test]
fn nested_storage_only_offers_splits_that_complete_the_enclosing_payment() {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Rogue's Passage").unwrap(), &LAND)]);
    let (mut g, land) = game_with_land(3);
    let dragon = put(&mut g, P, "Sprite Dragon", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: dragon });
    let mut direct = g.clone();
    let mixed = [0, 1, 0, 1, 0, 0];
    reject(&mut direct, tap(land, 2, [0, 0, 0, 2, 0, 0]));
    act(&mut direct, tap(land, 2, mixed));
    pay(&mut direct);
    act(&mut g, start(land));
    assert_eq!(g.source_counter_choice().unwrap().minimum, 2);
    reject(&mut g, Action::ChooseSourceCounterAmount { amount: 1 });
    act(&mut g, Action::ChooseSourceCounterAmount { amount: 2 });
    if !g.object_view(land).tapped {
        pay(&mut g);
    }
    reject(
        &mut g,
        Action::ChooseMana {
            production: [0, 0, 0, 2, 0, 0],
        },
    );
    assert_eq!(
        g.legal_actions()
            .into_iter()
            .filter(|action| matches!(action, Action::ChooseMana { .. }))
            .collect::<Vec<_>>(),
        vec![Action::ChooseMana { production: mixed }]
    );
    act(&mut g, Action::ChooseMana { production: mixed });
    pay(&mut g);
    for game in [&mut direct, &mut g] {
        settle(game);
        assert_eq!(game.counter_count(land, STORAGE), 1);
        assert_eq!(game.state.players[0].mana, [0; 6]);
        assert!(game.on_battlefield(dragon));
    }
}

#[test]
fn large_counter_payments_have_bounded_menus_and_arbitrary_checked_color_allocations() {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Rogue's Passage").unwrap(), &LAND)]);
    let (mut g, land) = game_with_land(u64::from(u32::MAX));
    assert!(g.legal_actions().len() < 40);
    act(&mut g, start(land));
    assert_eq!(
        g.source_counter_choice().unwrap().maximum,
        u64::from(u32::MAX)
    );
    act(
        &mut g,
        Action::ChooseSourceCounterAmount {
            amount: 1_000_000_000,
        },
    );
    if !g.object_view(land).tapped {
        pay(&mut g);
    }
    assert!((5..=12).contains(&g.legal_actions().len()));
    let mixed = [1, 2, 3, 4, 999_999_990, 0];
    reject(
        &mut g,
        Action::ChooseMana {
            production: [1, 2, 3, 4, 999_999_991, 0],
        },
    );
    act(&mut g, Action::ChooseMana { production: mixed });
    assert_eq!(g.state.players[0].mana, mixed);
    assert_eq!(
        g.counter_count(land, STORAGE),
        u64::from(u32::MAX) - 1_000_000_000
    );
}

#[test]
fn storage_witnesses_ignore_floating_mana_ineligible_for_the_dragon() {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Rogue's Passage").unwrap(), &LAND)]);
    let (mut g, land) = game_with_land(6);
    let mage = put(&mut g, P, "Abstract Paintmage", Zone::Battlefield);
    let quality = mana_lots::Quality::capture(
        &g,
        mage,
        ManaQuality::restricted(ManaRestriction::InstantSorcery),
    );
    let floating = [0, 1, 0, 1, 0, 0];
    g.add_quality_mana(P, floating, Some(quality));
    let dragon = put(&mut g, P, "Sprite Dragon", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: dragon });
    act(&mut g, start(land));
    assert_eq!(g.source_counter_choice().unwrap().maximum, 6);
    act(&mut g, Action::ChooseSourceCounterAmount { amount: 6 });
    if !g.object_view(land).tapped {
        pay(&mut g);
    }
    let mixed = Action::ChooseMana {
        production: [0, 1, 0, 5, 0, 0],
    };
    assert!(g.legal_actions().contains(&mixed));
    act(&mut g, mixed);
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(dragon));
    assert_eq!(g.state.players[0].mana, [0, 1, 0, 5, 0, 0]);
}

#[test]
fn reflected_colors_ignore_counter_cost_and_restrictions_on_the_opposing_land() {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Rogue's Passage").unwrap(), &LAND)]);
    let mut g = scenario(P);
    let land = put(&mut g, P.other(), "Rogue's Passage", Zone::Battlefield);
    g.state.objects[land as usize].tapped = true;
    let stone = put(&mut g, P, "Fellwar Stone", Zone::Battlefield);
    g.state.players[0].mana = [0; 6];
    for i in 0..5 {
        let mut production = [0; 6];
        production[i] = 1;
        let mut branch = g.clone();
        act(&mut branch, tap(stone, 0, production));
        assert_eq!(branch.state.players[0].mana, production);
        if i == 3 {
            let shock = put(&mut branch, P, "Shock", Zone::Hand);
            announce(&mut branch, shock, &[Target::Player(P.other())]);
        }
    }
    reject(&mut g, tap(stone, 0, [0, 0, 0, 0, 0, 1]));
}

#[test]
fn each_affordable_storage_quantity_appears_once_before_choosing_its_colors() {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Rogue's Passage").unwrap(), &LAND)]);
    let (mut g, land) = game_with_land(65);
    let dragon = put(&mut g, P, "Sprite Dragon", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: dragon });
    act(&mut g, start(land));
    let amounts: Vec<_> = g
        .legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::ChooseSourceCounterAmount { amount } => Some(amount),
            _ => None,
        })
        .collect();
    assert_eq!(
        amounts.iter().filter(|&&n| n == 65).count(),
        1,
        "{amounts:?}"
    );
    assert_eq!(amounts.iter().filter(|&&n| n == 2).count(), 1);
    reject(&mut g, Action::ChooseSourceCounterAmount { amount: 1 });
    act(&mut g, Action::ChooseSourceCounterAmount { amount: 57 });
    if !g.object_view(land).tapped {
        pay(&mut g);
    }
    act(
        &mut g,
        Action::ChooseMana {
            production: [20, 14, 0, 13, 10, 0],
        },
    );
    pay(&mut g);
    assert_eq!(g.counter_count(land, STORAGE), 8);
}

#[test]
fn a_partial_colored_payment_can_reserve_nonadjacent_symbols_for_basic_lands() {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Rogue's Passage").unwrap(), &LAND)]);
    for storage_first in [true, false] {
        let (mut g, land) = game_with_land(6);
        put(&mut g, P, "Maskwood Nexus", Zone::Battlefield);
        let basics = ["Plains", "Plains", "Swamp", "Swamp"]
            .map(|name| put(&mut g, P, name, Zone::Battlefield));
        let dragon = put(&mut g, P, "Progenitus", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: dragon });
        for storage in [storage_first, !storage_first] {
            if storage {
                act(&mut g, start(land));
                let choice = g.source_counter_choice().unwrap();
                assert_eq!((choice.minimum, choice.maximum), (6, 6));
                assert!(
                    g.legal_actions()
                        .contains(&Action::ChooseSourceCounterAmount { amount: 6 })
                );
                reject(&mut g, Action::ChooseSourceCounterAmount { amount: 5 });
                act(&mut g, Action::ChooseSourceCounterAmount { amount: 6 });
                if !g.object_view(land).tapped {
                    pay(&mut g);
                }
                let allocation = Action::ChooseMana {
                    production: [0, 2, 0, 2, 2, 0],
                };
                assert!(g.legal_actions().contains(&allocation));
                act(&mut g, allocation);
            } else {
                for basic in basics {
                    act(&mut g, Action::TapMana { card: basic });
                }
            }
        }
        pay(&mut g);
        settle(&mut g);
        assert!(g.on_battlefield(dragon));
        assert_eq!(g.state.players[0].mana, [0; 6]);
    }
}

#[test]
fn total_storage_output_can_exceed_one_pool_column() {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Rogue's Passage").unwrap(), &LAND)]);
    let amount = u64::from(u32::MAX) + 1;
    let (mut g, land) = game_with_land(amount);
    let mixed = [u32::MAX, 1, 0, 0, 0, 0];
    let mut direct = g.clone();
    act(&mut direct, tap(land, amount, mixed));
    assert_eq!(direct.state.players[0].mana, mixed);
    act(&mut g, start(land));
    assert_eq!(g.source_counter_choice().unwrap().maximum, amount);
    act(&mut g, Action::ChooseSourceCounterAmount { amount });
    if !g.object_view(land).tapped {
        pay(&mut g);
    }
    act(&mut g, Action::ChooseMana { production: mixed });
    assert_eq!(g.state.players[0].mana, mixed);
    assert_eq!(g.counter_count(land, STORAGE), 0);
}

fn storage_and_two_duals(activate: bool) {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Rogue's Passage").unwrap(), &LAND)]);
    let (mut game, land) = game_with_land(2);
    let duals = ["Dismal Backwater"; 2].map(|name| put(&mut game, P, name, Zone::Battlefield));
    let zone = if activate {
        Zone::Battlefield
    } else {
        Zone::Hand
    };
    let dragon = put(&mut game, P, "Nicol Bolas, the Ravager", zone);
    let action = if activate {
        game.state.players[0].mana[5] = 3;
        Action::AnnounceActivate {
            card: dragon,
            ability: 0,
            counter_payment: Counters::default(),
        }
    } else {
        Action::AnnounceCast { card: dragon }
    };
    let mut announced = game.clone();
    // Independently prove this payment with an explicit pre-float.
    let ur = tap(land, 2, [0, 1, 0, 1, 0, 0]);
    act(&mut game, ur.clone());
    let black = |card| Action::ActivateMana {
        card,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production: [0, 0, 1, 0, 0, 0],
    };
    for dual in duals {
        act(&mut game, black(dual));
    }
    act(&mut game, action.clone());
    pay(&mut game);
    assert!(announced.legal_actions().contains(&action), "{action:?}");
    act(&mut announced, action);
    reject(&mut announced, tap(land, 2, [0, 1, 1, 0, 0, 0]));
    act(&mut announced, ur);
    for dual in duals {
        act(&mut announced, black(dual));
    }
    pay(&mut announced);
    for g in [&mut game, &mut announced] {
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert_eq!(g.counter_count(land, STORAGE), 0);
        settle(g);
        assert_eq!(
            g.object_view(dragon).name(),
            if activate {
                "Nicol Bolas, the Arisen"
            } else {
                "Nicol Bolas, the Ravager"
            }
        );
    }
}

#[test]
fn storage_can_provide_a_color_missing_from_dual_lands_for_a_spell() {
    storage_and_two_duals(false);
}

#[test]
fn storage_can_provide_a_color_missing_from_dual_lands_for_an_activation() {
    storage_and_two_duals(true);
}

#[test]
fn two_storage_activations_share_the_remaining_colors_with_a_single_dual_land() {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Rogue's Passage").unwrap(), &LAND)]);
    for dual_first in [false, true] {
        let mut g = scenario(P);
        g.state.players[0].mana = [0; 6];
        let mut add = |dual: bool| {
            if dual {
                put(&mut g, P, "Tranquil Cove", Zone::Battlefield)
            } else {
                let source = put(&mut g, P, "Rogue's Passage", Zone::Battlefield);
                g.add_counter(source, STORAGE, 2);
                source
            }
        };
        let a = add(dual_first);
        let b = add(false);
        let c = add(!dual_first);
        let (dual, storage) = if dual_first { (a, c) } else { (c, a) };
        let dragon = put(&mut g, P, "Niv-Mizzet Reborn", Zone::Hand);
        let cast = Action::AnnounceCast { card: dragon };
        let mut announced = g.clone();
        let produce = [
            tap(storage, 2, [0, 0, 1, 1, 0, 0]),
            tap(b, 2, [0, 1, 0, 0, 1, 0]),
            Action::ActivateMana {
                card: dual,
                ability: 0,
                counter_payment: Counters::default(),
                payment: [0; 6],
                production: [1, 0, 0, 0, 0, 0],
            },
        ];
        for action in &produce {
            act(&mut g, action.clone());
        }
        act(&mut g, cast.clone());
        pay(&mut g);
        assert!(
            announced.legal_actions().contains(&cast),
            "dual first = {dual_first}"
        );
        act(&mut announced, cast);
        reject(&mut announced, tap(storage, 2, [1, 1, 0, 0, 0, 0]));
        for action in produce {
            act(&mut announced, action);
        }
        pay(&mut announced);
        for paid in [&g, &announced] {
            assert_eq!(paid.state.players[P.index()].mana, [0; 6]);
            assert_eq!(paid.object_view(dragon).zone, Zone::Stack);
            for source in [dual, storage, b] {
                assert!(paid.object_view(source).tapped);
                assert_eq!(paid.counter_count(source, STORAGE), 0);
            }
        }
    }
}
