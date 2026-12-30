pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage(5),
            Instruction::DestroyAllEquipmentAttachedToTarget { group: 0 },
        ],
    ),
    ..CardRules::EMPTY
};
