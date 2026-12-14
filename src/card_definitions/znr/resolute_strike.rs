pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 2,
            },
            Instruction::MayAttachControlledEquipment {
                recipient: 0,
                required_subtype: Some("Warrior"),
            },
        ],
    ),
    ..CardRules::EMPTY
};
