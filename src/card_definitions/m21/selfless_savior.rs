pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO.with_self_sacrifice(),
        one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::INDESTRUCTIBLE,
        }],
    )],
    ..CardRules::EMPTY
};
