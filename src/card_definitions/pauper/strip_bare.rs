pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::DestroyAllAurasAndEquipmentAttachedToTarget { group: 0 }],
    ),
    ..CardRules::EMPTY
};
