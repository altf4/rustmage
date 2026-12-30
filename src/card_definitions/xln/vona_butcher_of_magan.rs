// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::VIGILANCE.union(Keywords::LIFELINK),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurn,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                life: 7,
                ..ActivationCost::TAP
            },
            one(TargetRule::NONLAND_PERMANENT),
            &[Instruction::DESTROY],
        )
    }],
    ..CardRules::EMPTY
};
