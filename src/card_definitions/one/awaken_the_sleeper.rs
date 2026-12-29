pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap(Subject::Targets),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::may_if(OptionalCondition::TargetIsEquipped(0), 1),
            Instruction::DestroyAllEquipmentAttachedToTarget { group: 0 },
        ],
    ),
    ..CardRules::EMPTY
};
