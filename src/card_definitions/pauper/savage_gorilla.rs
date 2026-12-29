pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Blue, ChoiceColor::Black],
            ))
        },
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, -3, -3),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
