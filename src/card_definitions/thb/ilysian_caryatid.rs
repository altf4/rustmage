pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::TapChoiceAtCreaturePowerThreshold {
            colors: colors::ALL,
            power: 4,
            below: 1,
            at_least: 2,
        },
    )])],
    ..CardRules::EMPTY
};
