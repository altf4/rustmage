use super::{announce_activation, finish_targets, pass_pair};
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

#[test]
fn massacre_wurm_shrinks_opposing_creatures_and_copies_keep_each_dying_controller() {
    let owner = Player::P0;
    let opponent = owner.other();
    let mut game = scenario(owner);
    let borrowed = put(&mut game, owner, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let friendly = put(&mut game, owner, "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let wurm = put(&mut game, owner, "Massacre Wurm", Zone::Hand);
    let favor = put(&mut game, opponent, "Return the Favor", Zone::Hand);
    game.change_controller(game.object_ref(borrowed), opponent);
    cast(&mut game, wurm, None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(wurm).zone, Zone::Battlefield);
    assert_eq!(game.state.stack.len(), 1);
    pass_pair(&mut game);
    for dead in [borrowed, enemy] {
        assert_eq!(game.object_view(dead).zone, Zone::Graveyard);
    }
    assert_eq!(stats(&game, friendly), (2, 2));
    assert_eq!(stats(&game, giant), (1, 1));
    choose(&mut game, |action| {
        matches!(action, Action::PutTrigger { .. })
    });
    assert_eq!(game.state.stack.len(), 2);
    let original = game.state.stack.last().unwrap().id;

    let mut without_copy = game.clone();
    settle(&mut without_copy);
    let shock = put(&mut without_copy, owner, "Shock", Zone::Hand);
    cast(&mut without_copy, shock, Some(Target::Card(friendly)));
    settle(&mut without_copy);
    assert_eq!(without_copy.object_view(friendly).zone, Zone::Graveyard);
    assert_eq!(without_copy.state.players[owner.index()].life, 20);
    assert_eq!(without_copy.state.players[opponent.index()].life, 16);

    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: favor });
    act(&mut game, Action::ChooseMode { mode: 0 });
    let target = Action::ChooseTarget {
        target: Target::Stack(original),
    };
    let before_target = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == target)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(opponent, game.revision(), index)
        .unwrap();
    act(&mut game, target);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&before_target).unwrap();
    assert_eq!(indexed.snapshot(), before_target);
    finish_targets(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[owner.index()].life, 20);
    assert_eq!(game.state.players[opponent.index()].life, 14);
}

const DENY_GRAVE_EXILE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeExiled],
    }],
    ..CardRules::EMPTY
};

#[test]
fn scavenging_ooze_checks_the_legal_targets_type_even_when_exile_is_prevented() {
    let player = Player::P0;
    let opponent = player.other();
    let fixture = Card::from_name("Leyline of Hope").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &DENY_GRAVE_EXILE)]);
    for deny_exile in [false, true] {
        for (target_name, target_owner, reward) in
            [("Grizzly Bears", opponent, 1_u64), ("Forest", player, 0)]
        {
            let mut game = scenario(player);
            let ooze = put(&mut game, player, "Scavenging Ooze", Zone::Battlefield);
            let target = put(&mut game, target_owner, target_name, Zone::Graveyard);
            if deny_exile {
                spawn(&mut game, opponent, fixture, Zone::Battlefield);
            }
            game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 0];
            announce_activation(&mut game, ooze, 0);
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(target),
                },
            );
            finish_targets(&mut game);
            pay(&mut game);
            assert_eq!(game.state.players[player.index()].mana, [0; 6]);
            let mut gone = game.clone();
            gone.move_object(target, Zone::Battlefield);
            settle(&mut gone);
            assert_eq!(gone.state.players[player.index()].life, 20);
            assert_eq!(gone.object_view(ooze).counters.plus_one, 0);

            settle(&mut game);
            assert_eq!(
                game.object_view(target).zone,
                if deny_exile {
                    Zone::Graveyard
                } else {
                    Zone::Exile
                }
            );
            assert_eq!(
                game.state.players[player.index()].life,
                20 + i128::from(reward)
            );
            assert_eq!(game.object_view(ooze).counters.plus_one, reward);
        }
    }
}

#[test]
fn cling_to_dust_checks_a_legal_target_even_if_exile_fails() {
    let player = Player::P0;
    let fixture = Card::from_name("Leyline of Hope").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &DENY_GRAVE_EXILE)]);
    for (name, life, drawn) in [("Grizzly Bears", 23, 0), ("Forest", 20, 1)] {
        let mut game = scenario(player);
        spawn(&mut game, player.other(), fixture, Zone::Battlefield);
        let target = put(&mut game, player.other(), name, Zone::Graveyard);
        let spell = put(&mut game, player, "Cling to Dust", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(target)));

        let mut stale = game.clone();
        stale.move_object(target, Zone::Battlefield);
        stale.move_object(target, Zone::Graveyard);
        settle(&mut stale);
        let p = &stale.state.players[player.index()];
        assert_eq!((p.life, p.cards_drawn_this_turn), (20, 0));

        settle(&mut game);
        assert_eq!(game.object_view(target).zone, Zone::Graveyard);
        let p = &game.state.players[player.index()];
        assert_eq!((p.life, p.cards_drawn_this_turn), (life, drawn), "{name}");
    }
}

#[test]
fn a_creature_card_and_a_creature_card_exiled_this_way_differ_under_prevention() {
    let player = Player::P1;
    let fixture = Card::from_name("Leyline of Hope").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &DENY_GRAVE_EXILE)]);
    for (name, token, needs_exile) in [
        ("Ignis Scientia", 5246, true),
        ("General's Enforcer", 5241, false),
        ("Ethereal Absolution", 5477, false),
    ] {
        for prevent in [false, true] {
            let mut game = scenario(player);
            if prevent {
                spawn(&mut game, player.other(), fixture, Zone::Battlefield);
            }
            let source = put(&mut game, player, name, Zone::Battlefield);
            game.state.objects[source as usize].summoning_sick = false;
            let target = put(&mut game, player.other(), "Grizzly Bears", Zone::Graveyard);
            announce_activation(&mut game, source, 0);
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(target),
                },
            );
            finish_targets(&mut game);
            pay(&mut game);
            settle(&mut game);
            assert_eq!(
                game.object_view(target).zone,
                if prevent {
                    Zone::Graveyard
                } else {
                    Zone::Exile
                }
            );
            let tokens: Vec<_> = game
                .observe(player)
                .objects
                .into_iter()
                .filter(|o| o.controller == player && o.zone == Zone::Battlefield && o.is_token())
                .map(|o| o.card)
                .collect();
            let expected = (!(prevent && needs_exile)).then_some(Card::from_catalogue_id(token));
            assert_eq!(
                tokens,
                expected.as_slice(),
                "{name} with prevention = {prevent}"
            );
        }
    }
}
