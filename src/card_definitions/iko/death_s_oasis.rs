use crate::engine::Zone;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::YOUR_CREATURE_DIES.nontoken(),
        &[
            Instruction::mill(PlayerSet::Controller, 2),
            Instruction::ReturnGraveyardCreatureBelowDepartureManaValue,
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(1)).with_self_sacrifice(),
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::GreatestManaValue(CountFilter::controlled(
                CREATURE_KIND,
            ))),
        )],
    )],
    ..CardRules::EMPTY
};
