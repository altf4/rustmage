pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: generic(3),
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::Tap(Subject::Source),
        ],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 6,
        colored: [0, 0, 0, 2, 0, 0],
    })],
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
