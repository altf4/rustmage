use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const PROTECTION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PlayerProtectionUntilNextTurn],
    ),
    ..CardRules::EMPTY
};
const AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Player {
        opponent_only: false,
    }))),
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn temporary_protection_sheds_player_auras_and_rechecks_both_players_targets() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &PROTECTION),
        (Card::from_name("Pacifism").unwrap(), &AURA),
    ]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let aura = put(&mut game, player, "Pacifism", Zone::Hand);
    cast(&mut game, aura, Some(Target::Player(player)));
    settle(&mut game);
    assert_eq!(game.object_view(aura).attached_to_player, Some(player));

    let own_shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, own_shock, Some(Target::Player(player)));
    let grant = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, grant, None);
    settle(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert!(game.observe(other).player_damage_shields[0].protection_from_everything);

    for controller in [player, other] {
        let mut branch = game.clone();
        if controller != player {
            act(&mut branch, Action::Pass);
        }
        let shock = put(&mut branch, controller, "Shock", Zone::Hand);
        act(&mut branch, Action::AnnounceCast { card: shock });
        reject(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Player(player),
            },
        );
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Player(other),
            },
        );
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.state.players[other.index()].life, 18);
    }
    game.state.active = other;
    game.begin_turn();
    assert!(!game.observe(other).player_damage_shields.is_empty());
    game.state.active = player;
    game.begin_turn();
    assert!(game.observe(player).player_damage_shields.is_empty());
}

#[test]
fn temporary_protection_prevents_both_players_sources_and_honors_unpreventable_damage() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &PROTECTION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let grant = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, grant, None);
    settle(&mut game);
    for controller in [player, player.other()] {
        let source = put(&mut game, controller, "Grizzly Bears", Zone::Battlefield);
        for preventable in [true, false] {
            let before = game.state.players[player.index()].life;
            let event = DamageEvent {
                preventable,
                source: game.damage_source(source),
                target: Target::Player(player),
                amount: 3,
                combat: controller != player,
            };
            game.apply_damage_batch(&[event]);
            game.advance_replacements(false);
            assert_eq!(
                game.state.players[player.index()].life,
                if preventable { before } else { before - 3 }
            );
        }
    }
}
