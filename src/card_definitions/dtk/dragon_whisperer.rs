pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::RED),
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FLYING,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
            &[Instruction::grow(Subject::Source, 1, 0)],
        ),
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::ControlledTotalCreaturePower, 8),
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Red; 2])),
                &[Instruction::create_tokens(Card::from_catalogue_id(5293), 1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
