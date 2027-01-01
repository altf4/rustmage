pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::SourceCurrentlyAttacking,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
            one(TargetRule::CREATURE),
            &[
                Instruction::damage(1),
                Instruction::ProhibitBlocksThisCombat(Subject::Targets),
            ],
        )
    }],
    ..CardRules::EMPTY
};
