pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(8)),
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 5, 5),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE,
            },
        ],
    )],
    ..CardRules::EMPTY
};
