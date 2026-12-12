pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksOrBlocks,
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeSourceAtEndCombat],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        disturb_cost: Some(ManaCost {
            generic: 1,
            colored: [1, 1, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
