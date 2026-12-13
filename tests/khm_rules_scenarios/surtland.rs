use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const FLINGER: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Sacrifice,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        kinds: 1,
                        keywords: Keywords::NONE,
                        other: true,
                        source_only: false,
                        nonland: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                    amount: 1,
                    optional_skip: Some(1),
                },
                Instruction::ReflexiveSacrificedPowerWithSubtypeBonus {
                    ability: 1,
                    subtype: "Giant",
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Any),
            program: &[Instruction::DamageScaled(
                AmountValue::ReflexiveSacrificedPower,
            )],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn an_attacking_flinger_uses_the_sacrificed_creatures_predeparture_power_and_subtype() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &FLINGER)]);
    for (victim_name, expected) in [("Grizzly Bears", 17), ("Three Tree Mascot", 14)] {
        let player = Player::P0;
        let mut game = scenario(player);
        let flinger = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let victim = put(&mut game, player, victim_name, Zone::Battlefield);
        let opposing = put(&mut game, player.other(), victim_name, Zone::Battlefield);
        game.add_counter(victim, CounterKind::PlusOne, 1);
        game.begin_step(Step::Attackers);
        game.state.pending = Pending::Attackers;
        act(&mut game, Action::Attack { card: flinger });
        act(&mut game, Action::FinishAttackers);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(player));
        for invalid in [flinger, opposing] {
            let action = Action::Sacrifice {
                object: game.object_ref(invalid),
            };
            reject(&mut game, action);
        }
        let mut decline = game.clone();
        act(&mut decline, Action::DeclineEffectPayment);
        assert_eq!(decline.object_view(victim).zone, Zone::Battlefield);
        assert_eq!(
            decline.observe(player).players[player.other().index()].life,
            20
        );

        let object = game.object_ref(victim);
        act(&mut game, Action::Sacrifice { object });
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player.other()),
            },
        );
        game.move_object(flinger, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(
            game.observe(player).players[player.other().index()].life,
            expected
        );
    }
}
