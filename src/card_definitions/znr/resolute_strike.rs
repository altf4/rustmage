pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::MayAttachControlledEquipment {
                recipient: 0,
                required_subtype: Some("Warrior"),
            },
        ],
    ),
    ..CardRules::EMPTY
};
