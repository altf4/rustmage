pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::tap(&[
            Instruction::ExertCost,
            Instruction::AddMana(ManaProduction::any_color(2)),
        ]),
    ],
    ..CardRules::EMPTY
};
