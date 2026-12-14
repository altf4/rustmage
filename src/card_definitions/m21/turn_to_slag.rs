pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Damage(5),
            Instruction::DestroyAllEquipmentAttachedToTarget { group: 0 },
        ],
    ),
    ..CardRules::EMPTY
};
