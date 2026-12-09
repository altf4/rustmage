pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap,
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::MayIfTargetIsEquipped { group: 0, skip: 1 },
            Instruction::DestroyAllEquipmentAttachedToTarget { group: 0 },
        ],
    ),
    ..CardRules::EMPTY
};
