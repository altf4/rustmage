pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::ChoiceStat {
            colors: colors::ALL,
            amount: &StatValue::LifeGainedThisTurn,
        })]),
    ],
    ..CardRules::EMPTY
};
