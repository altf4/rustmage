use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(5302),
            amount: AmountValue::DamagedPlayerStat(StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 16,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: false,
            })),
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn combat_damage_counts_current_artifacts_for_the_actual_player_damaged() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RULES)]);
    for player in [Player::P0, Player::P1] {
        for recipient in [player, player.other()] {
            let mut game = scenario(player);
            let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
            let removed = put(&mut game, recipient, "Candy Trail", Zone::Battlefield);
            put(
                &mut game,
                recipient.other(),
                "Candy Trail",
                Zone::Battlefield,
            );

            game.apply_damage_batch(&[DamageEvent {
                source: game.damage_source(source),
                target: Target::Player(recipient),
                amount: 2,
                preventable: true,
                combat: true,
            }]);
            game.advance_replacements(false);
            game.prepare_triggers();
            assert_eq!(game.state.stack.len(), 1);
            assert_eq!(game.state.stack[0].damage_event.unwrap().player, recipient);

            game.move_object(removed, Zone::Graveyard);
            for _ in 0..3 {
                put(&mut game, recipient, "Candy Trail", Zone::Battlefield);
            }
            settle(&mut game);
            let tokens = game
                .observe(player)
                .objects
                .into_iter()
                .filter(|object| {
                    object.zone == Zone::Battlefield
                        && object.is_token()
                        && object.controller == player
                        && game.has_subtype(object.id, "Treasure")
                })
                .count();
            assert_eq!(tokens, 3);
        }
    }
}
