const RED: ActivationCost = ActivationCost::mana(ManaCost {
    colored: [0, 0, 0, 1, 0, 0],
    generic: 0,
});
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    activated: &[
        ActivatedAbility::untargeted(RED, &[Instruction::grow(Subject::Source, 1, 0)]),
        ActivatedAbility::untargeted(
            RED,
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FIRST_STRIKE,
            }],
        ),
        ActivatedAbility::untargeted(
            RED,
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::HASTE,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
