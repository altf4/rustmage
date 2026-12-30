// Complete printed obligations from the pinned Oracle and full XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::Untap(Subject::Targets),
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::MayAttachControlledEquipment {
                recipient: 0,
                required_subtype: Some("Dwarf"),
            },
        ],
    ),
    ..CardRules::EMPTY
};
