const DEPARTURES: StatValue = StatValue::AtLeast {
    value: &StatValue::CardsLeftGraveyardThisTurn,
    minimum: 3,
};
const FOOD: StatValue = StatValue::FoodSacrificedThisTurn;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::Sum(&[DEPARTURES, FOOD]), 1),
        ..ActivatedAbility::untargeted(
            ActivationCost {
                life: 1,
                ..ActivationCost::TAP
            },
            &[Instruction::draw(1)],
        )
    }],
    ..CardRules::EMPTY
};
