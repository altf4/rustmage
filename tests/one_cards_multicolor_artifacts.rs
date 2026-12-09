use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activation(card: CardId, ability: u16, oil: u64) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: if oil == 0 {
            Counters::default()
        } else {
            Counters::of(CounterKind::Oil, oil)
        },
    }
}

fn commit(game: &mut Game, target: Option<CardId>) {
    if let Some(card) = target {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(game, Action::FinishTargets);
        }
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn one_multicolor_artifacts_war_whip_creates_rebel_and_only_discounts_other_equip() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Bladehold War-Whip", Zone::Hand);
    let weapon = put(&mut game, p, "Short Bow", Zone::Battlefield);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, source, None);
    settle(&mut game);
    let rebel = game.object_view(source).attached_to.unwrap();
    let token = game.object_view(rebel.card);
    assert!(token.is_token() && token.has_subtype("Rebel"));
    assert!(token.keywords.contains(Keywords::DOUBLE_STRIKE));
    assert_eq!((token.power, token.toughness), (2, 2));

    game.state.players[p.index()].mana = [0; 6];
    act(&mut game, activation(weapon, 0, 0));
    commit(&mut game, Some(creature));
    settle(&mut game);
    assert_eq!(
        game.object_view(weapon).attached_to,
        Some(game.object_ref(creature))
    );

    game.state.players[p.index()].mana = [1, 0, 0, 1, 0, 2];
    reject(&mut game, activation(source, 0, 0));
    game.state.players[p.index()].mana[5] = 3;
    act(&mut game, activation(source, 0, 0));
    commit(&mut game, Some(creature));
    settle(&mut game);
    assert!(
        game.object_view(creature)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    assert!(
        !game
            .object_view(rebel.card)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
}

#[test]
fn one_multicolor_artifacts_charforger_counts_actual_other_creature_or_artifact_deaths() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Charforger", Zone::Hand);
    let artifact = put(&mut game, p, "Candy Trail", Zone::Battlefield);
    let both = put(&mut game, p, "Gingerbrute", Zone::Battlefield);
    let opposing = put(&mut game, p.other(), "Candy Trail", Zone::Battlefield);
    cast(&mut game, source, None);
    settle(&mut game);
    let goblin = game
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.is_token())
        .unwrap();
    assert_eq!((goblin.power, goblin.toughness, goblin.colors), (1, 1, 8));
    assert!(goblin.has_subtype("Phyrexian") && goblin.has_subtype("Goblin"));
    for (victim, count) in [(artifact, 1), (both, 2), (opposing, 2), (goblin.id, 3)] {
        game.move_object(victim, Zone::Graveyard);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.counter_count(source, CounterKind::Oil), count);
    }
    let land = game.top_library_card(p).unwrap();
    act(&mut game, activation(source, 0, 3));
    commit(&mut game, None);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Oil), 0);
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
}

#[test]
fn one_multicolor_artifacts_ravager_counts_oil_bearers_and_damages_only_enemy_creatures() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Cinderslash Ravager", Zone::Hand);
    let artifact = put(&mut game, p, "Candy Trail", Zone::Battlefield);
    let ally = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    game.add_counter(artifact, CounterKind::Oil, 3);
    game.add_counter(enemy, CounterKind::Oil, 2);
    game.state.players[p.index()].mana = [0, 0, 0, 1, 1, 2];
    reject(&mut game, Action::AnnounceCast { card: source });
    game.add_counter(ally, CounterKind::Oil, 1);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    assert_eq!(stats(&game, source), (5, 5));
    assert!(
        game.object_view(source)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    assert_eq!(game.object_view(enemy).damage, 1);
    assert_eq!(game.object_view(ally).damage, 0);
}

#[test]
fn one_multicolor_artifacts_migloz_pays_matching_oil_and_mana_for_each_ability() {
    let p = Player::P0;
    for ability in 0..3 {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Migloz, Maze Crusher", Zone::Hand);
        let artifact = put(&mut game, p.other(), "Candy Trail", Zone::Battlefield);
        cast(&mut game, source, None);
        settle(&mut game);
        assert_eq!(game.counter_count(source, CounterKind::Oil), 5);
        let amount = ability + 1;
        game.state.players[p.index()].mana = [0, 0, 0, 0, 0, u32::from(amount)];
        act(&mut game, activation(source, ability, u64::from(amount)));
        commit(&mut game, (ability == 2).then_some(artifact));
        settle(&mut game);
        assert_eq!(
            game.counter_count(source, CounterKind::Oil),
            5 - u64::from(amount)
        );
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
        match ability {
            0 => assert!(
                game.object_view(source)
                    .keywords
                    .contains(Keywords::VIGILANCE.union(Keywords::MENACE))
            ),
            1 => assert_eq!(stats(&game, source), (6, 6)),
            _ => assert_eq!(game.object_view(artifact).zone, Zone::Graveyard),
        }
    }
}

#[test]
fn one_multicolor_artifacts_chimera_uses_cast_oil_and_only_targets_after_optional_discard() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Serum-Core Chimera", Zone::Battlefield);
    let small = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    let land = put(&mut game, p, "Island", Zone::Hand);
    let discarded = put(&mut game, p, "Grizzly Bears", Zone::Library);
    assert!(game.object_view(source).keywords.contains(Keywords::FLYING));
    game.add_counter(source, CounterKind::Oil, 2);
    reject(&mut game, activation(source, 0, 3));
    cast(&mut game, shock, Some(Target::Player(p.other())));
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Oil), 3);
    act(&mut game, activation(source, 0, 3));
    commit(&mut game, None);
    passes(&mut game);
    assert_eq!(game.object_view(discarded).zone, Zone::Hand);
    let object = game.object_ref(land);
    reject(
        &mut game,
        Action::ChooseHandCard {
            object: Some(object),
        },
    );
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseHandCard { object: None });
    settle(&mut decline);
    assert_eq!(decline.object_view(small).zone, Zone::Battlefield);
    let object = game.object_ref(discarded);
    act(
        &mut game,
        Action::ChooseHandCard {
            object: Some(object),
        },
    );
    assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(small),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(small).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(source, CounterKind::Oil), 0);
}

#[test]
fn one_multicolor_artifacts_malcator_counts_three_entries_including_departed_artifacts() {
    let p = Player::P1;
    for additional in [1, 2] {
        let mut game = scenario(p);
        game.create_tokens(p, Card::from_catalogue_id(5246), additional, false);
        let departed = game
            .observe(p)
            .objects
            .into_iter()
            .find(|o| o.is_token())
            .unwrap()
            .id;
        game.move_object(departed, Zone::Exile);
        let source = put(&mut game, p, "Malcator, Purity Overseer", Zone::Hand);
        cast(&mut game, source, None);
        settle(&mut game);
        game.begin_step(Step::End);
        game.prepare_triggers();
        settle(&mut game);
        let golems: Vec<_> = game
            .observe(p)
            .objects
            .into_iter()
            .filter(|o| o.is_token() && o.zone == Zone::Battlefield && o.has_subtype("Golem"))
            .collect();
        assert_eq!(golems.len(), additional as usize);
        for golem in golems {
            assert_eq!(
                (golem.power, golem.toughness, golem.colors, golem.kinds & 17),
                (3, 3, 0, 17)
            );
        }
    }
}
