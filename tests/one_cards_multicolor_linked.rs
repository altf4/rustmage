use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(game: &mut Game, card: CardId) {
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

#[test]
fn one_multicolor_linked_atraxa_reveals_ten_assigning_distinct_slots_including_kindred() {
    let p = Player::P0;
    let mut game = scenario(p);
    let names = [
        "Forest",
        "Mountain",
        "Grizzly Bears",
        "Llanowar Elves",
        "Candy Trail",
        "Firdoch Core",
        "Opt",
        "Shock",
        "Divination",
        "Phyrexian Arena",
    ];
    let cards = names.map(|name| put(&mut game, p, name, Zone::Library));
    let source = put(&mut game, p, "Atraxa, Grand Unifier", Zone::Hand);
    cast(&mut game, source, None);
    passes(&mut game);
    passes(&mut game);
    let kinds = Keywords::FLYING
        .union(Keywords::VIGILANCE)
        .union(Keywords::DEATHTOUCH)
        .union(Keywords::LIFELINK);
    assert!(game.object_view(source).keywords.contains(kinds));
    assert_eq!(
        game.observe(p.other())
            .library_selection
            .unwrap()
            .remaining
            .len(),
        10
    );
    for index in [5, 4, 6, 8, 9, 0, 2] {
        act(&mut game, Action::SelectLibrary { card: cards[index] });
    }
    for index in [1, 3, 7] {
        reject(&mut game, Action::SelectLibrary { card: cards[index] });
    }
    act(&mut game, Action::FinishLibrarySelection);
    settle(&mut game);
    for (index, card) in cards.into_iter().enumerate() {
        assert_eq!(
            game.object_view(card).zone,
            if [1, 3, 7].contains(&index) {
                Zone::Library
            } else {
                Zone::Hand
            }
        );
    }
}

#[test]
fn one_multicolor_linked_kethek_uses_actual_sacrifice_and_skips_equal_or_legendary() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Kethek, Crucible Goliath", Zone::Battlefield);
    let sacrifice = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let names = [
        "Opt",
        "Grizzly Bears",
        "Rona, Herald of Invasion",
        "Hill Giant",
    ];
    let cards = names.map(|name| put(&mut game, p, name, Zone::Library));
    game.begin_step(Step::End);
    game.prepare_triggers();
    passes(&mut game);
    let prohibited = game.object_ref(source);
    reject(&mut game, Action::Sacrifice { object: prohibited });
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert_eq!(decline.object_view(sacrifice).zone, Zone::Battlefield);
    let object = game.object_ref(sacrifice);
    act(&mut game, Action::Sacrifice { object });
    assert_eq!(game.object_view(sacrifice).zone, Zone::Graveyard);
    assert_eq!(
        game.observe(p.other())
            .library_selection
            .unwrap()
            .remaining
            .len(),
        3
    );
    reject(&mut game, Action::SelectLibrary { card: cards[2] });
    act(&mut game, Action::SelectLibrary { card: cards[1] });
    act(&mut game, Action::FinishLibrarySelection);
    settle(&mut game);
    assert_eq!(game.object_view(cards[1]).zone, Zone::Battlefield);
    assert_eq!(game.top_library_card(p), Some(cards[0]));
}

#[test]
fn one_multicolor_linked_melira_latches_poison_after_exile_and_returns_to_owner() {
    let p = Player::P1;
    let other = p.other();
    let mut game = scenario(other);
    let source = put(&mut game, p, "Melira, the Living Cure", Zone::Battlefield);
    let first = put(&mut game, other, "Prologue to Phyresis", Zone::Hand);
    let second = put(&mut game, other, "Prologue to Phyresis", Zone::Hand);
    let artifact = put(&mut game, other, "Prophetic Prism", Zone::Battlefield);
    game.record_control(game.object_ref(artifact), p, None);
    cast(&mut game, first, None);
    settle(&mut game);
    assert_eq!(game.observe(p).players[p.index()].poison_counters, 1);
    assert!(game.observe(p).players[p.index()].poison_counters_prohibited_until_cleanup);
    if game.actor() == Some(other) {
        act(&mut game, Action::Pass);
    }
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    target(&mut game, artifact);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    if game.actor() == Some(p) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, second, None);
    settle(&mut game);
    assert_eq!(game.observe(p).players[p.index()].poison_counters, 1);

    let old = game.object_ref(artifact);
    game.move_object(artifact, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(game.object_view(artifact).controller, other);
    assert_ne!(game.object_ref(artifact), old);
}

#[test]
fn one_multicolor_linked_ria_battle_cry_feeds_actual_prevented_damage_mites() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(
        &mut game,
        p,
        "Ria Ivor, Bane of Bladehold",
        Zone::Battlefield,
    );
    let ally = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    target(&mut game, ally);
    settle(&mut game);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in [source, ally] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);
    assert_eq!(stats(&game, ally), (3, 2));
    assert_eq!(stats(&game, source), (3, 4));
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    let tokens: Vec<_> = game
        .observe(p)
        .objects
        .into_iter()
        .filter(|o| o.is_token())
        .collect();
    assert_eq!(tokens.len(), 3);
    assert_eq!(game.state.players[p.other().index()].life, 17);
    for token in tokens {
        assert_eq!(
            (
                token.power,
                token.toughness,
                token.toxic,
                token.colors,
                token.kinds & 17
            ),
            (1, 1, 1, 0, 17)
        );
        assert!(token.has_subtype("Mite") && token.has_subtype("Phyrexian"));
        assert!(token.keywords.contains(Keywords::CANT_BLOCK));
    }
}

#[test]
fn one_multicolor_linked_evangelist_needs_corrupted_and_opponent_target_at_both_checks() {
    let p = Player::P0;
    for starts in [2, 3] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Vivisection Evangelist", Zone::Hand);
        let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
        let friend = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        game.state.players[p.other().index()].poison_counters = starts;
        cast(&mut game, source, None);
        passes(&mut game);
        assert!(
            game.object_view(source)
                .keywords
                .contains(Keywords::VIGILANCE)
        );
        if starts == 3 {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(friend),
                },
            );
            target(&mut game, enemy);
            let mut drops = game.clone();
            drops.state.players[p.other().index()].poison_counters = 2;
            settle(&mut drops);
            assert_eq!(drops.object_view(enemy).zone, Zone::Battlefield);
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(enemy).zone,
            if starts == 3 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}
