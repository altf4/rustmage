//! Live private library access, distinct printed/granted Plot prices, and exact pending X.
use std::num::NonZeroU32;

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const LIBRARY_PLOT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LookAtLibraryTop],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::PlotFromLibraryTop],
        },
    ],
    ..CardRules::EMPTY
};

fn fixture_card() -> Card {
    Card::from_name("Short Bow").unwrap()
}

fn top_plot(game: &Game, id: CardId, colored: Mana, generic: u32, x_symbols: u32) -> Action {
    Action::AnnounceLibraryTopPlot {
        object: game.object_ref(id),
        cost: ManaCost { colored, generic },
        phyrexian_life: None,
        x_symbols: NonZeroU32::new(x_symbols),
    }
}

fn pay_plot(game: &mut Game) {
    choose(game, |action| matches!(action, Action::PayPlot { .. }));
}

#[test]
fn fblthp_plots_phyrexian_costs() {
    let p = Player::P0;
    for (name, mana, life) in [
        ("Bear Cub", [0, 0, 0, 0, 1, 1], 0),
        ("Omnath, Locus of All", [1, 1, 1, 1, 1, 0], 0),
        ("Omnath, Locus of All", [1, 1, 0, 1, 1, 0], 2),
        ("Jace, the Perfected Mind", [0, 2, 0, 0, 0, 2], 0),
        ("Jace, the Perfected Mind", [0, 1, 0, 0, 0, 2], 2),
        ("Ajani, Sleeper Agent", [2, 0, 0, 0, 1, 1], 0),
        ("Ajani, Sleeper Agent", [1, 0, 0, 0, 2, 1], 0),
        ("Ajani, Sleeper Agent", [1, 0, 0, 0, 1, 1], 2),
    ] {
        let mut g = scenario(p);
        put(&mut g, p, "Fblthp, Lost on the Range", Zone::Battlefield);
        let id = put(&mut g, p, name, Zone::Library);
        g.state.players[p.index()].mana = mana;

        let action = g
            .legal_actions()
            .into_iter()
            .find(|a| {
                let Action::AnnounceLibraryTopPlot {
                    object,
                    phyrexian_life,
                    cost,
                    ..
                } = a
                else {
                    return false;
                };
                object.card == id
                    && phyrexian_life.map_or(0, std::num::NonZeroU16::get) == life
                    && cost
                        .colored
                        .iter()
                        .zip(mana)
                        .all(|(needed, available)| *needed <= available)
            })
            .unwrap_or_else(|| panic!("missing plot for {name} with {mana:?}"));
        if life > 0 {
            let mut short = g.clone();
            short.state.players[p.index()].life = 1;
            reject(&mut short, action.clone());
            let mut exact = g.clone();
            exact.state.players[p.index()].life = 2;
            assert!(exact.legal_actions().contains(&action));
        }
        crate::otj_e_l::apply_raw_and_index(&mut g, action);
        assert_eq!(g.state.players[p.index()].life, 20);
        assert_eq!(
            g.observe(p)
                .plot_payment
                .unwrap()
                .phyrexian_life
                .map_or(0, |n| n.get()),
            life
        );
        assert!(g.observe(p.other()).plot_payment.is_none());
        pay_plot(&mut g);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert_eq!(g.state.players[p.index()].life, 20 - i128::from(life));
    }
}

#[test]
fn phyrexian_plot_reserves_life_through_mana_abilities() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Fblthp, Lost on the Range", Zone::Battlefield);
    // Plot is a special action, so the Sylex does not prohibit its life cost.
    put(&mut g, p, "Karn's Sylex", Zone::Battlefield);
    let land = put(&mut g, p, "Starting Town", Zone::Battlefield);
    let id = put(&mut g, p, "Jace, the Perfected Mind", Zone::Library);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    let action = Action::AnnounceLibraryTopPlot {
        object: g.object_ref(id),
        cost: ManaCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 2,
        },
        phyrexian_life: std::num::NonZeroU16::new(2),
        x_symbols: None,
    };
    g.state.players[p.index()].life = 2;
    reject(&mut g, action.clone());
    let mut guarded = g.clone();
    let island = put(&mut guarded, p, "Island", Zone::Battlefield);
    crate::otj_e_l::apply_raw_and_index(&mut guarded, action.clone());
    // Life payable to Plot is reserved even if a painless source
    // would let us announce the special action in the first place.
    let pay_life = |card| Action::ActivateMana {
        card,
        ability: 1,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production: [0, 1, 0, 0, 0, 0],
    };
    reject(&mut guarded, pay_life(land));
    crate::otj_e_l::apply_raw_and_index(&mut guarded, Action::TapMana { card: island });
    assert!(
        guarded
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::PayPlot { .. }))
    );
    g.state.players[p.index()].life = 4;
    let wire = serde_json::to_value(&action).unwrap();
    assert_eq!(serde_json::from_value::<Action>(wire).unwrap(), action);
    // Adarkar Wastes deals damage as a separate effect. Generate the
    // mana before plotting, and observe the actual life loss.
    let mut wastes = g.clone();
    wastes.state.objects[land as usize].tapped = true;
    let pain = put(&mut wastes, p, "Adarkar Wastes", Zone::Battlefield);
    reject(&mut wastes, action.clone());
    crate::otj_e_l::apply_raw_and_index(&mut wastes, pay_life(pain));
    assert_eq!(wastes.state.players[p.index()].life, 3);
    crate::otj_e_l::apply_raw_and_index(&mut wastes, action.clone());
    pay_plot(&mut wastes);
    assert_eq!(wastes.state.players[p.index()].life, 1);
    assert_eq!(wastes.object_view(id).zone, Zone::Exile);

    crate::otj_e_l::apply_raw_and_index(&mut g, action);
    crate::otj_e_l::apply_raw_and_index(&mut g, pay_life(land));
    assert_eq!(g.state.players[p.index()].life, 3);
    pay_plot(&mut g);
    assert_eq!(g.state.players[p.index()].life, 1);
    assert_eq!(g.object_view(id).zone, Zone::Exile);
}

#[test]
fn phyrexian_plot_can_gain_the_needed_life_while_generating_mana() {
    let p = Player::P0;
    for (blue, generic) in [(1, 0), (1, 2), (0, 2)] {
        let mut g = scenario(p);
        put(&mut g, p, "Fblthp, Lost on the Range", Zone::Battlefield);
        let henge = put(&mut g, p, "The Great Henge", Zone::Battlefield);
        let id = put(&mut g, p, "Jace, the Perfected Mind", Zone::Library);
        let island = (blue == 0).then(|| put(&mut g, p, "Island", Zone::Battlefield));
        g.state.players[p.index()].mana = [0, blue, 0, 0, 0, generic];
        g.state.players[p.index()].life = 1;
        let plot = Action::AnnounceLibraryTopPlot {
            object: g.object_ref(id),
            cost: ManaCost {
                colored: [0, 1, 0, 0, 0, 0],
                generic: 2,
            },
            phyrexian_life: std::num::NonZeroU16::new(2),
            x_symbols: None,
        };
        let mut short = g.clone();
        short.state.objects[henge as usize].tapped = true;
        reject(&mut short, plot.clone());
        let before = g.snapshot();
        reject(&mut g, plot.clone());
        assert_eq!(g.snapshot(), before);
        // An immediate spend cannot skip the life cost, even with
        // enough floating mana and an untapped source of life gain.
        if generic == 2 && blue == 1 {
            let mut unpaid = g.clone();
            let Action::AnnounceLibraryTopPlot {
                object,
                cost,
                phyrexian_life,
                x_symbols,
            } = plot
            else {
                unreachable!()
            };
            unpaid.begin_library_top_plot(p, object, cost, phyrexian_life, x_symbols);
            let payment = unpaid.state.players[p.index()].mana;
            reject(&mut unpaid, Action::PayPlot { payment });
        }
        crate::otj_e_l::apply_raw_and_index(
            &mut g,
            Action::ActivateMana {
                card: henge,
                ability: 0,
                counter_payment: Counters::default(),
                payment: [0; 6],
                production: [0, 0, 0, 0, 2, 0],
            },
        );
        assert_eq!(g.state.players[p.index()].life, 3);
        crate::otj_e_l::apply_raw_and_index(&mut g, plot);
        if let Some(card) = island {
            crate::otj_e_l::apply_raw_and_index(&mut g, Action::TapMana { card });
        }
        pay_plot(&mut g);
        assert_eq!(g.state.players[p.index()].life, 1);
        assert_eq!(g.state.players[p.index()].mana.iter().sum::<u32>(), generic);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
}

#[test]
fn phyrexian_plot_exiles_its_source_before_ashiok_replaces_payment() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Fblthp, Lost on the Range", Zone::Battlefield);
    put(&mut g, p, "Ashiok, Wicked Manipulator", Zone::Battlefield);
    let a = put(&mut g, p, "Plains", Zone::Library);
    let b = put(&mut g, p, "Island", Zone::Library);
    let top = put(&mut g, p, "Omnath, Locus of All", Zone::Library);
    g.state.players[p.index()].mana = [1, 1, 0, 1, 1, 0];
    choose(&mut g, |a| {
        matches!(
            a,
            Action::AnnounceLibraryTopPlot {
                phyrexian_life: Some(_),
                ..
            }
        )
    });
    pay_plot(&mut g);
    for id in [top, a, b] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(g.state.players[p.index()].life, 20);
    assert_eq!(g.observe(p).plotted_cards.len(), 1);
    assert_eq!(g.observe(p).plotted_cards[0].object.card, top);
}

#[test]
fn library_plot_prices_are_separate_and_hand_reduction_does_not_apply() {
    let _rules = fixture_rules::activate(&[(fixture_card(), &LIBRARY_PLOT)]);
    let player = Player::P1;
    let mut game = scenario(player);
    put(&mut game, player, "Short Bow", Zone::Battlefield);
    put(
        &mut game,
        player,
        "Doc Aurlock, Grizzled Genius",
        Zone::Battlefield,
    );
    let hidden_next = put(&mut game, player, "Island", Zone::Library);
    let library = put(&mut game, player, "Freestrider Commando", Zone::Library);
    let hand = put(&mut game, player, "Freestrider Commando", Zone::Hand);
    let green = [0, 0, 0, 0, 1, 0];
    let printed_plot = top_plot(&game, library, green, 3, 0);
    let mana_cost_plot = top_plot(&game, library, green, 2, 0);
    let hand_plot = Action::AnnouncePlot { card: hand };

    let view = game.observe(player).known_library_top[player.index()].unwrap();
    assert_eq!(view.object, game.object_ref(library));
    assert!(game.observe(player.other()).known_library_top[player.index()].is_none());
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 1];
    assert!(game.legal_actions().contains(&hand_plot));
    reject(&mut game, printed_plot.clone());
    reject(&mut game, mana_cost_plot.clone());

    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 3];
    let checkpoint = game.snapshot();
    for (announce, left) in [(printed_plot, 0), (mana_cost_plot.clone(), 1)] {
        let mut branch = game.clone();
        let mut indexed = game.clone();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == announce)
            .unwrap();
        act(&mut branch, announce);
        indexed.apply_index(player, game.revision(), index).unwrap();
        assert_eq!(branch.snapshot(), indexed.snapshot());
        let payment = branch.observe(player).plot_payment.unwrap();
        assert!(payment.from_library);
        assert_eq!(payment.object, game.object_ref(library));
        assert!(branch.observe(player.other()).plot_payment.is_none());
        assert_eq!(
            branch.observe(player).known_library_top[player.index()]
                .unwrap()
                .object,
            payment.object,
        );

        pay_plot(&mut branch);
        pay_plot(&mut indexed);
        assert_eq!(branch.snapshot(), indexed.snapshot());
        assert_eq!(branch.state.players[player.index()].mana[5], left);
        assert_eq!(branch.object_view(library).zone, Zone::Exile);
        assert_eq!(
            branch.observe(player).known_library_top[player.index()]
                .unwrap()
                .object,
            branch.object_ref(hidden_next),
        );
        assert!(branch.observe(player.other()).known_library_top[player.index()].is_none());
        assert_eq!(
            branch.state.players[player.index()].spells_cast_this_turn,
            0
        );
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(indexed.snapshot(), game.snapshot());
    }

    // The old announcement cannot be used once its card is no longer the top.
    put(&mut game, player, "Forest", Zone::Library);
    reject(&mut game, mana_cost_plot);
    assert!(
        !game
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::AnnounceLibraryTopPlot { .. }))
    );
}

#[test]
fn library_plot_uses_actual_mana_symbols_and_ignores_an_inset_face() {
    let _rules = fixture_rules::activate(&[(fixture_card(), &LIBRARY_PLOT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Short Bow", Zone::Battlefield);
    let hybrid = put(&mut game, player, "Rakshasa's Bargain", Zone::Library);
    let fully_colored = top_plot(&game, hybrid, [0, 1, 1, 0, 1, 0], 0, 0);
    let fully_generic = top_plot(&game, hybrid, [0; 6], 6, 0);
    assert!(game.legal_actions().contains(&fully_colored));
    assert!(game.legal_actions().contains(&fully_generic));
    game.state.players[player.index()].mana = [0, 1, 1, 0, 1, 0];
    reject(&mut game, fully_generic);
    act(&mut game, fully_colored);
    pay_plot(&mut game);

    let adventurer = put(
        &mut game,
        player,
        "Elusive Otter // Grove's Bounty",
        Zone::Library,
    );
    let front_cost = top_plot(&game, adventurer, [0, 1, 0, 0, 0, 0], 0, 0);
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    act(&mut game, front_cost);
    pay_plot(&mut game);
    game.state.turn += 1;
    assert!(
        game.legal_actions()
            .contains(&Action::AnnouncePlotted { card: adventurer })
    );
    assert!(game.legal_actions().contains(&Action::AnnouncePlottedFace {
        card: adventurer,
        face: CastFace::Adventure,
    }));
}

#[test]
fn choosing_x_for_the_special_action_does_not_carry_it_into_the_later_spell() {
    let _rules = fixture_rules::activate(&[(fixture_card(), &LIBRARY_PLOT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Short Bow", Zone::Battlefield);
    let spring = put(&mut game, player, "Mind Spring", Zone::Library);
    game.state.players[player.index()].mana = [0, 2, 0, 0, 0, 3];
    let plot = top_plot(&game, spring, [0, 2, 0, 0, 0, 0], 0, 1);
    act(&mut game, plot);
    let choice = game.observe(player).x_choice.unwrap();
    assert_eq!(
        choice.intervals,
        vec![XInterval {
            minimum: 0,
            maximum: 3
        }]
    );
    assert!(game.observe(player.other()).x_choice.is_none());
    reject(&mut game, Action::ChooseX { value: 4 });
    act(&mut game, Action::ChooseX { value: 3 });
    pay_plot(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);

    game.state.turn += 1;
    act(&mut game, Action::AnnouncePlotted { card: spring });
    assert!(game.x_choice().is_none());
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().x, Some(0));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
}
