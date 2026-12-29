pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(8)),
        TargetPlan::up_to(1, TargetRule::OTHER_CREATURE),
        &[
            Instruction::grow(Subject::Source, 3, 3),
            Instruction::grow(Subject::Targets, 3, 3),
        ],
    )],
    ..CardRules::EMPTY
};
