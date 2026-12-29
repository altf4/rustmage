pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(
            StatValue::ControlledCreatureKeywordCount(Keywords::FLYING),
            1,
        ),
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::RED),
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FLYING,
            }],
        )
    }],
    ..CardRules::EMPTY
};
