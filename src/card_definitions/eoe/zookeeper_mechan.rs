pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana(ManaCost::with_symbols(6, &[ChoiceColor::Red])),
                one(TargetRule::YOUR_CREATURE),
                &[Instruction::grow(Subject::Targets, 4, 0)],
            )
        },
    ],
    ..CardRules::EMPTY
};
