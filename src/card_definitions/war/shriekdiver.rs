// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(1)),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::HASTE,
        }],
    )],
    ..CardRules::EMPTY
};
