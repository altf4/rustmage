//! Rules scenarios for ONE's last black collector numbers and black Jumpstart card.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn place_triggers(game: &mut Game) {
    game.prepare_triggers();
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
}

#[test]
fn vraska_compleated_spends_life_and_zero_loyalty_proliferates() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let vraska = put(&mut game, player, "Vraska, Betrayal's Sting", Zone::Hand);
    let aspirant = put(&mut game, player, "Scheming Aspirant", Zone::Battlefield);
    game.state.players[opponent.index()].poison_counters = 1;
    act(&mut game, Action::AnnounceCast { card: vraska });
    for life in [0, 2] {
        let mut branch = game.clone();
        let cost = branch
            .observe(player)
            .cost_choices
            .into_iter()
            .find(|choice| choice.phyrexian_life.unwrap_or(0) == life)
            .unwrap();
        act(&mut branch, Action::ChooseSpellCost { cost: cost.index });
        if life != 0 {
            act(&mut branch, Action::BeginOrderedCosts);
            for cost in [CastCostClause::Life(life), CastCostClause::Mana] {
                let clause = branch
                    .observe(player)
                    .cast_costs
                    .unwrap()
                    .clauses
                    .iter()
                    .position(|row| row.clause == cost && !row.paid)
                    .unwrap() as u16;
                act(&mut branch, Action::ChooseCastCost { clause });
            }
        }
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(
            branch.counter_count(vraska, CounterKind::Loyalty),
            6 - u64::from(life)
        );
        assert_eq!(
            branch.state.players[player.index()].life,
            20 - i128::from(life)
        );
        let action = Action::Activate {
            card: vraska,
            ability: 0,
            target: None,
            payment: [0; 6],
            counter_payment: Counters::default(),
        };
        act(&mut branch, action);
        pass_pair(&mut branch);
        act(&mut branch, Action::ProliferatePlayer { player: opponent });
        act(&mut branch, Action::FinishProliferate);
        assert_eq!(branch.hand_count(player), 1);
        assert_eq!(
            branch.state.stack.last().unwrap().source.unwrap().id,
            aspirant
        );
        settle(&mut branch);
        assert_eq!(
            branch.state.players[player.index()].life,
            21 - i128::from(life)
        );
        assert_eq!(branch.state.players[opponent.index()].life, 18);
        assert_eq!(branch.state.players[opponent.index()].poison_counters, 2);
    }
}

#[test]
fn sheoldreds_edict_modes_are_untargeted_and_have_distinct_choices() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let master = put(
        &mut game,
        opponent,
        "Stinging Hivemaster",
        Zone::Battlefield,
    );
    let headcleaver = put(
        &mut game,
        opponent,
        "Sheoldred's Headcleaver",
        Zone::Battlefield,
    );
    assert!(game.keywords(headcleaver).contains(Keywords::MENACE));
    assert_eq!(game.object_view(headcleaver).toxic, 2);
    assert_eq!(game.object_view(master).toxic, 1);
    game.move_object(master, Zone::Graveyard);
    place_triggers(&mut game);
    settle(&mut game);
    let mite = game.controlled_token_ids(opponent).next().unwrap();
    assert_eq!(game.object_view(mite).toxic, 1);
    assert!(game.keywords(mite).contains(Keywords::CANT_BLOCK));
    let walker = put(
        &mut game,
        opponent,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let edict = put(&mut game, player, "Sheoldred's Edict", Zone::Hand);
    let victims = [headcleaver, mite, walker];
    for (mode, victim) in victims.into_iter().enumerate() {
        let mut branch = game.clone();
        act(&mut branch, Action::AnnounceCast { card: edict });
        act(&mut branch, Action::ChooseMode { mode: mode as u16 });
        pay(&mut branch);
        assert!(branch.state.stack.last().unwrap().targets.is_empty());
        pass_pair(&mut branch);
        assert_eq!(branch.actor(), Some(opponent));
        assert_eq!(
            branch
                .legal_actions()
                .into_iter()
                .filter(|action| matches!(action, Action::Sacrifice { .. }))
                .collect::<Vec<_>>(),
            vec![Action::Sacrifice {
                object: branch.object_ref(victim)
            }]
        );
        let object = branch.object_ref(victim);
        act(&mut branch, Action::Sacrifice { object });
        assert!(!branch.on_battlefield(victim));
    }
}

#[test]
fn vraan_limits_batches_while_vat_reaches_its_exact_counter_cost() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(
        &mut game,
        player,
        "Vraan, Executioner Thane",
        Zone::Battlefield,
    );
    let vat = put(&mut game, player, "Vat of Rebirth", Zone::Battlefield);
    let first = put(&mut game, player, "Gingerbrute", Zone::Battlefield);
    let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let third = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let wreckage = put(&mut game, player, "Short Bow", Zone::Battlefield);
    game.sacrifice_batch(&[(player, first), (player, second)]);
    place_triggers(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
    assert_eq!(game.state.players[opponent.index()].life, 18);
    assert_eq!(game.counter_count(vat, CounterKind::Oil), 2);
    game.sacrifice_batch(&[(player, third), (player, wreckage)]);
    place_triggers(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
    assert_eq!(game.counter_count(vat, CounterKind::Oil), 4);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: vat,
            ability: 0,
            counter_payment: Counters::of(CounterKind::Oil, 4),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(third),
        },
    );
    pay(&mut game);
    assert!(game.object_view(vat).tapped);
    assert_eq!(game.counter_count(vat, CounterKind::Oil), 0);
    settle(&mut game);
    assert_eq!(game.object_view(third).zone, Zone::Battlefield);
}

#[test]
fn kinzu_exiles_the_death_card_and_retains_its_toxic_in_the_copy() {
    let player = Player::P1;
    let mut game = scenario(player);
    let kinzu = put(
        &mut game,
        player,
        "Kinzu of the Bleak Coven",
        Zone::Battlefield,
    );
    let victim = put(
        &mut game,
        player,
        "Sheoldred's Headcleaver",
        Zone::Battlefield,
    );
    assert!(game.keywords(kinzu).contains(Keywords::FLYING));
    game.move_object(victim, Zone::Graveyard);
    place_triggers(&mut game);
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionLife);
    assert_eq!(declined.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(declined.state.players[player.index()].life, 20);
    act(&mut game, Action::PayResolutionLife);
    settle(&mut game);
    let copy = game.controlled_token_ids(player).next().unwrap();
    assert!(game.keywords(copy).contains(Keywords::MENACE));
    assert_eq!((game.stats(copy).power, game.stats(copy).toughness), (1, 1));
    assert_eq!(game.object_view(copy).toxic, 3);
    assert_eq!(game.object_view(victim).zone, Zone::Exile);
    assert_eq!(game.state.players[player.index()].life, 18);
}

#[test]
fn vraskas_fall_without_sacrifice_changes_necrotitans_resolving_condition() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let necrotitan = put(&mut game, player, "Ravenous Necrotitan", Zone::Hand);
    let fall = put(&mut game, player, "Vraska's Fall", Zone::Hand);
    game.state.players[opponent.index()].poison_counters = 2;
    cast(&mut game, necrotitan, None);
    pass_pair(&mut game);
    let mut uncorrupted = game.clone();
    pass_pair(&mut uncorrupted);
    let object = uncorrupted.object_ref(necrotitan);
    act(&mut uncorrupted, Action::Sacrifice { object });
    assert_eq!(uncorrupted.object_view(necrotitan).zone, Zone::Graveyard);
    cast(&mut game, fall, None);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].poison_counters, 3);
    assert_eq!(game.object_view(necrotitan).zone, Zone::Battlefield);
}

#[test]
fn testament_selects_privately_then_vat_emergence_can_steal_a_graveyard_card() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let testament = put(&mut game, player, "Testament Bearer", Zone::Battlefield);
    let opponent_card = put(&mut game, opponent, "Hill Giant", Zone::Graveyard);
    let whisper = put(&mut game, player, "Whisper of the Dross", Zone::Library);
    let vat = put(&mut game, player, "Vat Emergence", Zone::Library);
    let remainder = put(&mut game, player, "Pestilent Syphoner", Zone::Library);
    game.move_object(testament, Zone::Graveyard);
    place_triggers(&mut game);
    pass_pair(&mut game);
    assert!(game.observe(opponent).library_selection.is_none());
    reject(&mut game, Action::FinishLibrarySelection);
    act(&mut game, Action::SelectLibrary { card: vat });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.object_view(vat).zone, Zone::Hand);
    assert_eq!(game.object_view(whisper).zone, Zone::Graveyard);
    assert_eq!(game.object_view(remainder).zone, Zone::Graveyard);

    game.state.players[opponent.index()].poison_counters = 1;
    cast(&mut game, vat, Some(Target::Card(opponent_card)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(opponent_card).controller, player);
    assert_eq!(game.object_view(opponent_card).owner, opponent);
    act(&mut game, Action::ProliferatePlayer { player: opponent });
    act(&mut game, Action::FinishProliferate);
    assert_eq!(game.state.players[opponent.index()].poison_counters, 2);

    game.move_object(whisper, Zone::Hand);
    cast(&mut game, whisper, Some(Target::Card(opponent_card)));
    pass_pair(&mut game);
    assert_eq!(
        (
            game.stats(opponent_card).power,
            game.stats(opponent_card).toughness
        ),
        (2, 2)
    );
    act(&mut game, Action::FinishProliferate);
}
