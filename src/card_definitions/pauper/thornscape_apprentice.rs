pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::RED),
            one(TargetRule::CREATURE),
            &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FIRST_STRIKE,
            }],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::WHITE),
            one(TargetRule::CREATURE),
            &[Instruction::Tap(Subject::Targets)],
        ),
    ],
    ..CardRules::EMPTY
};
