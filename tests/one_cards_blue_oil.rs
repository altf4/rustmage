use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, card: CardId, ability: u16, oil: u64, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::of(CounterKind::Oil, oil),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if game
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::PayCosts { .. }))
    {
        pay(game);
    }
}

fn scry_to_top(game: &mut Game, player: Player) {
    while game.observe(player).library_choice.is_some() {
        choose(game, |action| {
            matches!(
                action,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Top,
                    ..
                }
            )
        });
    }
}

#[test]
fn surgeon_sovereign_and_trawler_gain_oil_from_committed_noncreature_casts() {
    let player = Player::P0;
    for provider in ["Atmosphere Surgeon", "Serum Sovereign", "Trawler Drake"] {
        let mut game = scenario(player);
        let card = put(&mut game, player, provider, Zone::Hand);
        cast(&mut game, card, None);
        settle(&mut game);
        let before = game.counter_count(card, CounterKind::Oil);
        let divination = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, divination, None);
        settle(&mut game);
        assert_eq!(game.counter_count(card, CounterKind::Oil), before + 1);

        match provider {
            "Atmosphere Surgeon" => {
                let creature = put(
                    &mut game,
                    player.other(),
                    "Grizzly Bears",
                    Zone::Battlefield,
                );
                activate(&mut game, card, 0, 1, Some(Target::Card(creature)));
                settle(&mut game);
                assert!(game.keywords(creature).contains(Keywords::FLYING));
                assert_eq!(game.counter_count(card, CounterKind::Oil), 0);
            }
            "Serum Sovereign" => {
                activate(&mut game, card, 0, 1, None);
                pass(&mut game);
                assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
                scry_to_top(&mut game, player);
                assert_eq!(game.counter_count(card, CounterKind::Oil), 0);
            }
            _ => {
                assert_eq!(before, 1);
                assert_eq!(stats(&game, card), (2, 2));
            }
        }
    }
}

#[test]
fn font_and_watchful_blisterzoa_use_current_or_departure_oil() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let font = put(&mut game, player, "Font of Progress", Zone::Hand);
    let jellyfish = put(&mut game, player, "Watchful Blisterzoa", Zone::Hand);
    cast(&mut game, font, None);
    settle(&mut game);
    assert_eq!(game.counter_count(font, CounterKind::Oil), 2);
    activate(&mut game, font, 0, 0, Some(Target::Player(opponent)));
    game.add_counter(font, CounterKind::Oil, 1);
    game.move_object(font, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].library.len(), 5);

    game.state.players[player.index()].mana = [8; 6];
    cast(&mut game, jellyfish, None);
    settle(&mut game);
    assert_eq!(game.counter_count(jellyfish, CounterKind::Oil), 1);
    game.add_counter(jellyfish, CounterKind::Oil, 2);
    game.move_object(jellyfish, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
}

#[test]
fn raptor_strider_and_immobilizer_pay_their_own_oil_counters() {
    let player = Player::P0;
    let mut game = scenario(player);
    let raptor = put(&mut game, player, "Gitaxian Raptor", Zone::Hand);
    let strider = put(&mut game, player, "Meldweb Strider", Zone::Hand);
    let immobilizer = put(&mut game, player, "Tamiyo's Immobilizer", Zone::Hand);
    for card in [raptor, strider, immobilizer] {
        game.state.players[player.index()].mana = [8; 6];
        cast(&mut game, card, None);
        settle(&mut game);
    }
    activate(&mut game, raptor, 0, 1, None);
    settle(&mut game);
    assert_eq!(stats(&game, raptor), (2, 3));
    assert_eq!(game.counter_count(raptor, CounterKind::Oil), 2);

    let mut crew = game.clone();
    let crew_member = put(&mut crew, player, "Hill Giant", Zone::Battlefield);
    let crew_ref = crew.object_ref(crew_member);
    act(
        &mut crew,
        Action::AnnounceActivate {
            card: strider,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    act(&mut crew, Action::ChooseCrewer { object: crew_ref });
    act(&mut crew, Action::FinishCrew);
    settle(&mut crew);
    assert_eq!(stats(&crew, strider), (5, 5));
    assert_eq!(crew.counter_count(strider, CounterKind::Oil), 1);

    assert!(!game.object_view(strider).is_creature());
    activate(&mut game, strider, 0, 1, None);
    settle(&mut game);
    assert_eq!(stats(&game, strider), (5, 5));
    assert!(game.keywords(strider).contains(Keywords::VIGILANCE));
    activate(&mut game, immobilizer, 0, 1, Some(Target::Card(strider)));
    settle(&mut game);
    assert!(game.object_view(strider).tapped);
    assert_eq!(game.counter_count(immobilizer, CounterKind::Oil), 3);
}

#[test]
fn mindsplice_and_spelldancer_change_next_spell_cost_and_copy() {
    let player = Player::P0;
    let mut game = scenario(player);
    let apparatus = put(&mut game, player, "Mindsplice Apparatus", Zone::Hand);
    let dancer = put(&mut game, player, "Mercurial Spelldancer", Zone::Hand);
    for card in [apparatus, dancer] {
        cast(&mut game, card, None);
        settle(&mut game);
    }
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.counter_count(apparatus, CounterKind::Oil), 1);
    game.add_counter(apparatus, CounterKind::Oil, 1);
    game.add_counter(dancer, CounterKind::Oil, 2);
    game.state.objects[dancer as usize].summoning_sick = false;
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: dancer });
    act(&mut game, Action::FinishAttackers);
    pass(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass(&mut game);
    pass(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.counter_count(dancer, CounterKind::Oil), 0);

    game.state.step = Step::Main2;
    game.state.priority = player;
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    let divination = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, divination, None);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(game.counter_count(dancer, CounterKind::Oil), 1);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 4);
}
