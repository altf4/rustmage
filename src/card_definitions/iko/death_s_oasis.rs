use crate::engine::Zone;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            nontoken: true,
            ..DepartureRule::YOUR_CREATURE_DIES
        }),
        &[
            Instruction::mill(PlayerSet::Controller, 2),
            Instruction::ReturnGraveyardCreatureBelowDepartureManaValue,
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::GreatestManaValue(CountFilter::controlled(
                CREATURE_KIND,
            ))),
        )],
    )],
    ..CardRules::EMPTY
};
