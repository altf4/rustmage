//! Core Set 2020 creature bodies and shared targeted spell effects.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(game: &mut Game, id: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
}

fn activate(game: &mut Game, source: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
}

fn pay_if_needed(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn printed_creature_sizes_and_keyword_combat_traits() {
    let player = Player::P0;
    for (name, size, keyword) in [
        ("Bastion Enforcer", (3, 2), Keywords::NONE),
        ("Coral Merfolk", (2, 1), Keywords::NONE),
        ("Fortress Crab", (1, 6), Keywords::NONE),
        ("Imperial Outrider", (1, 5), Keywords::NONE),
        ("Ironclad Krovod", (2, 5), Keywords::NONE),
        ("Prowling Caracal", (3, 1), Keywords::NONE),
        ("Daybreak Chaplain", (1, 3), Keywords::LIFELINK),
        ("Fencing Ace", (1, 1), Keywords::DOUBLE_STRIKE),
        (
            "Griffin Sentinel",
            (1, 3),
            Keywords::FLYING.union(Keywords::VIGILANCE),
        ),
        ("Moat Piranhas", (3, 3), Keywords::DEFENDER),
        ("Phantom Warrior", (2, 2), Keywords::CANT_BE_BLOCKED),
    ] {
        let mut game = scenario(player);
        let creature = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, creature, None);
        settle(&mut game);
        assert!(game.on_battlefield(creature), "{name}");
        assert_eq!(stats(&game, creature), size, "{name}");
        assert_eq!(game.keywords(creature), keyword, "{name}");
        assert_eq!(
            game.object_view(creature).card.has_rules_abilities(),
            keyword != Keywords::NONE,
            "{name}"
        );
    }
}

#[test]
fn shared_entry_draw_and_life_use_the_printed_recipient_and_amount() {
    let player = Player::P1;
    for (name, keyword, draw, life) in [
        ("Cloudkin Seer", Keywords::FLYING, 1, 20),
        ("Dawning Angel", Keywords::FLYING, 0, 24),
    ] {
        let mut game = scenario(player);
        let card = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, card, None);
        settle(&mut game);
        assert!(game.keywords(card).contains(keyword), "{name}");
        assert_eq!(game.hand_count(player), draw, "{name}");
        assert_eq!(game.state.players[player.index()].life, life, "{name}");
        assert_eq!(
            game.state.players[player.other().index()].life,
            20,
            "{name}"
        );
    }

    let mut game = scenario(player);
    let orator = put(&mut game, player, "Impassioned Orator", Zone::Hand);
    cast(&mut game, orator, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);
    let alarm = put(&mut game, player, "Raise the Alarm", Zone::Hand);
    put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, alarm, None);
    pass_pair(&mut game);
    for _ in 0..8 {
        if game.state.stack.is_empty()
            && game.state.pending_triggers.is_empty()
            && game.state.pending == Pending::Priority
        {
            break;
        }
        choose(&mut game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    let soldiers: Vec<_> = game
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.zone == Zone::Battlefield && o.card == Card::from_catalogue_id(5318))
        .map(|(id, _)| game.object_view(id as CardId))
        .collect();
    assert_eq!(soldiers.len(), 2);
    assert!(soldiers.iter().all(|o| o.controller == player
        && o.is_token()
        && o.has_subtype("Soldier")
        && (o.power, o.toughness) == (1, 1)));
    assert_eq!(game.state.players[player.index()].life, 22);
}

#[test]
fn aura_entry_and_attachment_can_apply_to_different_creatures() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let bearer = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let gift = put(&mut game, player, "Angelic Gift", Zone::Hand);
    cast(&mut game, gift, Some(Target::Card(bearer)));
    settle(&mut game);
    assert!(game.keywords(bearer).contains(Keywords::FLYING));
    assert!(!game.keywords(enemy).contains(Keywords::FLYING));
    assert_eq!(game.hand_count(player), 1);
    let aegis = put(&mut game, player, "Glaring Aegis", Zone::Hand);
    cast(&mut game, aegis, Some(Target::Card(bearer)));
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bearer),
        },
    );
    target(&mut game, enemy);
    settle(&mut game);
    assert_eq!(stats(&game, bearer), (3, 5));
    assert!(game.object_view(enemy).tapped);
    assert!(!game.object_view(bearer).tapped);
}

#[test]
fn targeted_combat_spells_set_live_stats_and_use_only_surviving_targets() {
    let player = Player::P0;
    for (name, expected, gain, draw) in [
        ("Befuddle", (-2, 2), Keywords::NONE, 1),
        ("Moment of Heroism", (4, 4), Keywords::LIFELINK, 0),
    ] {
        let mut game = scenario(player);
        let creature = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let spell = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(creature)));
        let mut stale = game.clone();
        stale.move_object(creature, Zone::Exile);
        stale.move_object(creature, Zone::Battlefield);
        settle(&mut stale);
        assert_eq!(stats(&stale, creature), (2, 2), "{name}");
        assert_eq!(stale.hand_count(player), 0, "{name}");
        settle(&mut game);
        assert_eq!(stats(&game, creature), expected, "{name}");
        assert_eq!(game.keywords(creature), gain, "{name}");
        assert_eq!(game.hand_count(player), draw, "{name}");
        game.state.step = Step::End;
        pass_pair(&mut game);
        assert_eq!(stats(&game, creature), (2, 2), "{name}");
        assert_eq!(game.keywords(creature), Keywords::NONE, "{name}");
    }
}

#[test]
fn bone_to_ash_counters_a_creature_spell_and_draws() {
    let caster = Player::P0;
    let defender = caster.other();
    let mut game = scenario(caster);
    let creature = put(&mut game, caster, "Bear Cub", Zone::Hand);
    let other = put(&mut game, caster, "Shock", Zone::Hand);
    let counter = put(&mut game, defender, "Bone to Ash", Zone::Hand);
    cast(&mut game, creature, None);
    cast(&mut game, other, Some(Target::Player(caster)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: counter });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(other),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(creature),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(game.hand_count(defender), 1);
    assert_eq!(game.state.players[caster.index()].life, 18);
}

#[test]
fn graveyard_exile_protects_the_apostle_and_isolating_bounce_uses_live_power() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let apostle = put(
        &mut game,
        player,
        "Apostle of Purifying Light",
        Zone::Battlefield,
    );
    assert!(game.keywords(apostle).contains(Keywords::PROTECTION_BLACK));
    let grave_card = put(&mut game, opponent, "Murder", Zone::Graveyard);
    let aura = put(&mut game, opponent, "Short Bow", Zone::Battlefield);
    activate(&mut game, apostle);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(aura),
        },
    );
    target(&mut game, grave_card);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(grave_card).zone, Zone::Exile);

    let giant = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    game.add_counter(giant, CounterKind::PlusOne, 1);
    let isolation = put(&mut game, player, "Eternal Isolation", Zone::Hand);
    cast(&mut game, isolation, Some(Target::Card(giant)));
    settle(&mut game);
    assert_eq!(
        game.state.players[opponent.index()].library.first(),
        Some(&giant)
    );
}

#[test]
fn captivating_gyre_returns_surviving_creatures_to_their_owners() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let gyre = put(&mut game, player, "Captivating Gyre", Zone::Hand);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let stolen = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let missing = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let untouched = put(&mut game, player, "Serra Angel", Zone::Battlefield);
    game.record_control(game.object_ref(stolen), player, None);
    announce(
        &mut game,
        gyre,
        &[
            Target::Card(own),
            Target::Card(stolen),
            Target::Card(missing),
        ],
    );
    game.move_object(missing, Zone::Exile);
    settle(&mut game);
    for (id, owner) in [(own, player), (stolen, opponent)] {
        let view = game.object_view(id);
        assert_eq!((view.zone, view.owner), (Zone::Hand, owner));
    }
    assert!(game.on_battlefield(untouched));
    assert_eq!(game.object_view(missing).zone, Zone::Exile);
}

#[test]
fn the_miscreant_counts_another_live_named_creature() {
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Faerie Miscreant", Zone::Hand);
    let next = put(&mut game, player, "Faerie Miscreant", Zone::Hand);
    put(
        &mut game,
        player.other(),
        "Faerie Miscreant",
        Zone::Battlefield,
    );
    cast(&mut game, first, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    cast(&mut game, next, None);
    pass_pair(&mut game);
    let mut absent = game.clone();
    absent.move_object(first, Zone::Graveyard);
    settle(&mut absent);
    assert_eq!(
        absent.state.players[player.index()].cards_drawn_this_turn,
        0
    );
    settle(&mut game);
    assert!(game.keywords(next).contains(Keywords::FLYING));
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn self_only_activated_combat_bonuses_expire_this_turn() {
    let player = Player::P1;
    for (name, baseline, expected, existing, gain) in [
        (
            "Frilled Sea Serpent",
            (4, 6),
            (4, 6),
            Keywords::NONE,
            Keywords::CANT_BE_BLOCKED,
        ),
        (
            "Metropolis Sprite",
            (1, 2),
            (2, 1),
            Keywords::FLYING,
            Keywords::NONE,
        ),
        (
            "Moorland Inquisitor",
            (2, 2),
            (2, 2),
            Keywords::NONE,
            Keywords::FIRST_STRIKE,
        ),
    ] {
        let mut game = scenario(player);
        let creature = put(&mut game, player, name, Zone::Battlefield);
        let blocker = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        if name == "Frilled Sea Serpent" {
            assert!(game.can_block_pair(blocker, creature));
        }
        game.state.step = Step::Upkeep;
        activate(&mut game, creature);
        pay_if_needed(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, creature), expected, "{name}");
        assert_eq!(game.keywords(creature), existing.union(gain), "{name}");
        if name == "Frilled Sea Serpent" {
            assert!(game.observe(player).keyword_effects.iter().any(|effect| {
                effect.recipient == game.object_ref(creature)
                    && effect.keywords == Keywords::NONE
                    && effect.rules == Keywords::CANT_BE_BLOCKED
            }));
            assert!(!game.can_block_pair(blocker, creature));
        }
        game.state.step = Step::End;
        pass_pair(&mut game);
        assert_eq!(stats(&game, creature), baseline, "{name}");
        assert_eq!(game.keywords(creature), existing, "{name}");
        if name == "Frilled Sea Serpent" {
            game.begin_step(Step::Cleanup);
            game.finish_cleanup();
            assert!(game.can_block_pair(blocker, creature));
        }
    }
}

#[test]
fn officer_and_captain_boost_the_correct_creatures_until_cleanup() {
    let player = Player::P0;
    for (name, targeted) in [("Haazda Officer", true), ("Inspiring Captain", false)] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, name, Zone::Hand);
        let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        if targeted {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(enemy),
                },
            );
            target(&mut game, own);
        }
        settle(&mut game);
        assert_eq!(stats(&game, own), (3, 3), "{name}");
        assert_eq!(stats(&game, enemy), (2, 2), "{name}");
        assert_eq!(
            stats(&game, spell),
            if targeted { (3, 2) } else { (4, 4) },
            "{name}"
        );
        game.state.step = Step::End;
        pass_pair(&mut game);
        assert_eq!(stats(&game, own), (2, 2), "{name}");
    }
}
