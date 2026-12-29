// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(5))
        },
        &[
            Instruction::WaterbendCost(5),
            Instruction::CastFilteredHandFree(CastFilter::Noncreature),
        ],
    )],
    ..CardRules::EMPTY
};
