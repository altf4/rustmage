pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(3))
        },
        one(TargetRule::CREATURE),
        &[Instruction::cannot_be_blocked(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
