pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        &[
            Instruction::grow(Subject::Targets, 2, 0),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HEXPROOF,
            },
        ],
    )],
    ..CardRules::EMPTY
};
