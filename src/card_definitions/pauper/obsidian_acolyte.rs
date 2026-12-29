pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::PROTECTION_BLACK,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::WHITE),
        one(TargetRule::CREATURE),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::PROTECTION_BLACK,
        }],
    )],
    ..CardRules::EMPTY
};
