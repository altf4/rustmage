pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White]))
            },
            one(TargetRule::OTHER_CREATURE),
            &[Instruction::BlinkUntilEndStep { under_owner: true }],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White]))
            },
            one(TargetRule::OTHER_CREATURE),
            &[
                Instruction::ExertCost,
                Instruction::ExileUntilSourceLeaves(ExileFollowUp::None),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
