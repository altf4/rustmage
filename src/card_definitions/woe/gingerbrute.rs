// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HASTE,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)),
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::ONLY_HASTE_BLOCKERS,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::gain_life(3)],
        ),
    ],
    ..CardRules::EMPTY
};
