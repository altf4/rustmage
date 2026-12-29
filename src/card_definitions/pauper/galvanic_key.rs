pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(3))
        },
        one(TargetRule::ARTIFACT),
        &[Instruction::Untap(Subject::Targets)],
    )],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
