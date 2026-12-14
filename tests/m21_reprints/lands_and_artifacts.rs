use super::{announce_activation, pass_pair};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn scry(card: CardId, bottom: bool) -> Action {
    Action::ArrangeLibrary {
        card,
        destination: if bottom {
            LibraryDestination::Bottom
        } else {
            LibraryDestination::Top
        },
    }
}

fn mana_action(card: CardId, color: usize) -> Action {
    let mut production = [0; 6];
    production[color] = 1;
    Action::ActivateMana {
        card,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}

#[test]
fn each_temple_enters_tapped_scries_privately_and_offers_exactly_its_two_colors() {
    let player = Player::P0;
    for (name, colors) in [
        ("Temple of Epiphany", [1, 3]),
        ("Temple of Malady", [2, 4]),
        ("Temple of Mystery", [1, 4]),
        ("Temple of Silence", [0, 2]),
        ("Temple of Triumph", [0, 3]),
    ] {
        let mut game = scenario(player);
        let land = put(&mut game, player, name, Zone::Hand);
        let below = put(&mut game, player, "Forest", Zone::Library);
        let top = put(&mut game, player, "Opt", Zone::Library);
        game.state.players[player.index()].mana = [0; 6];
        act(&mut game, Action::PlayLand { card: land });
        assert!(game.object_view(land).tapped, "{name}");
        reject(&mut game, mana_action(land, colors[0]));
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(player));
        assert!(
            game.observe(player.other())
                .objects
                .iter()
                .all(|card| card.id != top)
        );
        let before = game.snapshot();
        let bottom = scry(top, true);
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == bottom)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, bottom);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(
            game.state.players[player.index()].library.last(),
            Some(&below)
        );
        game.restore(&before).unwrap();
        act(&mut game, scry(top, false));
        assert_eq!(
            game.state.players[player.index()].library.last(),
            Some(&top)
        );

        game.state.objects[land as usize].tapped = false;
        for color in 0..6 {
            let mut branch = game.clone();
            let action = mana_action(land, color);
            if colors.contains(&color) {
                act(&mut branch, action);
                let mut expected = [0; 6];
                expected[color] = 1;
                assert_eq!(
                    branch.state.players[player.index()].mana,
                    expected,
                    "{name}"
                );
                assert!(branch.object_view(land).tapped);
            } else {
                reject(&mut branch, action);
            }
        }
    }
}

#[test]
fn opt_draws_exactly_the_card_kept_or_the_card_beneath_a_bottomed_one() {
    let player = Player::P0;
    let mut game = scenario(player);
    let opt = put(&mut game, player, "Opt", Zone::Hand);
    let below = put(&mut game, player, "Swamp", Zone::Library);
    let top = put(&mut game, player, "Island", Zone::Library);
    cast(&mut game, opt, None);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    assert!(
        game.observe(player.other())
            .objects
            .iter()
            .all(|card| card.id != top)
    );
    let checkpoint = game.snapshot();
    for (bottom, drawn, stays) in [(false, top, below), (true, below, top)] {
        game.restore(&checkpoint).unwrap();
        act(&mut game, scry(top, bottom));
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
        assert_eq!(game.object_view(drawn).zone, Zone::Hand);
        assert_eq!(game.object_view(stays).zone, Zone::Library);
    }
}

#[test]
fn mazemind_tome_pays_pages_for_scry_and_draw_and_only_gains_life_if_it_exiles_itself() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let tome = put(&mut game, player, "Mazemind Tome", Zone::Battlefield);
    let top = put(&mut game, player, "Island", Zone::Library);
    let below = put(&mut game, player, "Swamp", Zone::Library);
    game.state.players[player.index()].mana = [0; 6];
    announce_activation(&mut game, tome, 0);
    pay(&mut game);
    assert!(game.object_view(tome).tapped);
    assert_eq!(game.object_view(tome).counters.get(CounterKind::Page), 1);
    pass_pair(&mut game);
    act(&mut game, scry(below, true));
    assert_eq!(
        game.state.players[player.index()].library.last(),
        Some(&top)
    );
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);

    game.state.objects[tome as usize].tapped = false;
    game.add_counter(tome, CounterKind::Page, 2);
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: tome,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
    announce_activation(&mut game, tome, 1);
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(game.object_view(tome).counters.get(CounterKind::Page), 4);
    assert_eq!(game.state.stack.len(), 2);
    assert!(matches!(
        game.state.stack.last().unwrap().kind,
        StackKind::TriggeredAbility { .. }
    ));
    assert_eq!(game.object_view(top).zone, Zone::Library);

    let mut removed = game.clone();
    act(&mut removed, Action::Pass);
    let removal = put(&mut removed, opponent, "Disenchant", Zone::Hand);
    cast(&mut removed, removal, Some(Target::Card(tome)));
    settle(&mut removed);
    assert_eq!(removed.object_view(tome).zone, Zone::Graveyard);
    assert_eq!(removed.state.players[player.index()].life, 20);
    assert_eq!(removed.object_view(top).zone, Zone::Hand);

    settle(&mut game);
    assert_eq!(game.object_view(tome).zone, Zone::Exile);
    assert_eq!(game.state.players[player.index()].life, 24);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
}

#[test]
fn vecna_latches_mazemind_tomes_original_state_trigger_and_requeues_it_in_cleanup() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let book = put(
        &mut game,
        player,
        "The Book of Vile Darkness",
        Zone::Battlefield,
    );
    let tome = put(&mut game, player, "Mazemind Tome", Zone::Battlefield);
    let tome_definition = game.object_view(tome).card;
    let eye = put(&mut game, player, "Eye of Vecna", Zone::Battlefield);
    let opposing_eye = put(&mut game, opponent, "Eye of Vecna", Zone::Battlefield);
    let hand = put(&mut game, player, "Hand of Vecna", Zone::Battlefield);
    let polymorph = put(&mut game, player, "True Polymorph", Zone::Hand);
    announce(
        &mut game,
        polymorph,
        &[Target::Card(tome), Target::Card(opposing_eye)],
    );
    pass_pair(&mut game);
    let transformed = game.object_ref(tome);
    act(
        &mut game,
        Action::KeepLegend {
            object: transformed,
        },
    );
    assert_eq!(game.object_view(tome).name, "Eye of Vecna");
    assert_eq!(game.object_view(eye).zone, Zone::Graveyard);

    announce_activation(&mut game, book, 0);
    if game.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(&mut game, Action::BeginOrderedCosts);
    }
    if matches!(game.state.pending, Pending::CastCosts { .. }) {
        let costs = game.observe(player).cast_costs.unwrap();
        let clause = costs
            .clauses
            .iter()
            .position(|row| row.clause == CastCostClause::Additional)
            .unwrap() as u16;
        act(&mut game, Action::ChooseCastCost { clause });
    }
    for id in [tome, hand] {
        let object = game.object_ref(id);
        act(&mut game, Action::ChooseAdditionalCost { object });
    }
    while game.state.announcing.is_some() {
        choose(&mut game, |action| {
            matches!(
                action,
                Action::ChooseCastCost { .. } | Action::PayCosts { .. }
            )
        });
    }
    settle(&mut game);
    for paid in [book, tome, hand] {
        assert_eq!(game.object_view(paid).zone, Zone::Exile);
    }
    assert_eq!(game.object_view(tome).card, tome_definition);
    assert!(game.on_battlefield(opposing_eye));
    let vecna = game
        .observe(player)
        .objects
        .into_iter()
        .find(|view| view.zone == Zone::Battlefield && view.is_token() && view.name == "Vecna")
        .unwrap();
    assert!(vecna.acquired_triggers.is_none());
    let (slot, template) = vecna
        .copied_triggers
        .as_ref()
        .unwrap()
        .templates()
        .iter()
        .enumerate()
        .find(|(_, template)| template.definition == tome_definition)
        .unwrap();
    assert_eq!(template.ability, 0);
    assert_ne!(slot, usize::from(template.ability));

    game.add_counter(vecna.id, CounterKind::Page, 3);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    game.add_counter(vecna.id, CounterKind::Page, 1);
    game.prepare_triggers();
    let current_trigger = |game: &Game| {
        let [trigger] = game.state.stack.as_slice() else {
            panic!("expected one original copied state trigger");
        };
        assert!(!trigger.is_copy);
        assert_eq!(
            trigger.source_identity(),
            Some((vecna.reference, vecna.card))
        );
        assert_eq!(
            trigger.kind,
            StackKind::TriggeredAbility {
                ability: template.ability
            }
        );
        assert_eq!(trigger.acquired_trigger_definition, Some(tome_definition));
        assert_eq!(trigger.acquired_link_cohort, Some(template.cohort));
        trigger.id
    };
    let original = current_trigger(&game);
    game.prepare_triggers();
    assert_eq!(current_trigger(&game), original);

    let turn = game.state.turn;
    let life = game.state.players[player.index()].life;
    let end = put(&mut game, player, "Discontinuity", Zone::Hand);
    cast(&mut game, end, None);
    pass_pair(&mut game);
    assert_eq!(game.state.step, Step::Cleanup);
    assert_eq!(game.state.turn, turn);
    assert_eq!(game.object_view(end).zone, Zone::Exile);
    assert_ne!(current_trigger(&game), original);
    settle(&mut game);
    assert_eq!(game.object_view(vecna.id).zone, Zone::Outside);
    assert_eq!(game.state.players[player.index()].life, life + 4);
}

#[test]
fn solemn_simulacrum_can_find_a_tapped_basic_and_independently_choose_its_death_draw() {
    let player = Player::P0;
    for found in [false, true] {
        let mut game = scenario(player);
        let solemn = put(&mut game, player, "Solemn Simulacrum", Zone::Hand);
        let basic = put(&mut game, player, "Mountain", Zone::Library);
        let nonbasic = put(&mut game, player, "Evolving Wilds", Zone::Library);
        let before = game.state.rng;
        cast(&mut game, solemn, None);
        pass_pair(&mut game);
        pass_pair(&mut game);
        act(&mut game, Action::ChooseOptional { accept: found });
        if found {
            reject(&mut game, Action::ChooseSearch { card: nonbasic });
            act(&mut game, Action::ChooseSearch { card: basic });
            if game.legal_actions().contains(&Action::FinishSearch) {
                act(&mut game, Action::FinishSearch);
            }
            assert_eq!(game.object_view(basic).zone, Zone::Battlefield);
            assert!(game.object_view(basic).tapped);
            assert_ne!(game.state.rng, before);
        } else {
            assert_eq!(game.object_view(basic).zone, Zone::Library);
            assert_eq!(game.state.rng, before);
        }
        settle(&mut game);
        let shock = put(&mut game, player, "Shock", Zone::Hand);
        let draw = *game.state.players[player.index()].library.last().unwrap();
        cast(&mut game, shock, Some(Target::Card(solemn)));
        pass_pair(&mut game);
        assert_eq!(game.object_view(solemn).zone, Zone::Graveyard);
        pass_pair(&mut game);
        act(&mut game, Action::ChooseOptional { accept: !found });
        settle(&mut game);
        assert_eq!(
            game.object_view(draw).zone,
            if found { Zone::Library } else { Zone::Hand }
        );
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            u64::from(!found)
        );
    }
}
