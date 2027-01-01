pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[
        ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
                &[Instruction::grow(Subject::Source, 2, 2)],
            )
        },
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
            &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::RED),
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::HASTE,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
