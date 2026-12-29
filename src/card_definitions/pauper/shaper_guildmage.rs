pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::WHITE),
            one(TargetRule::CREATURE),
            &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FIRST_STRIKE,
            }],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::BLACK),
            one(TargetRule::CREATURE),
            &[Instruction::grow(Subject::Targets, 1, 0)],
        ),
    ],
    ..CardRules::EMPTY
};
