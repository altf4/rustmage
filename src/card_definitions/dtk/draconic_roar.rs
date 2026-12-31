pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage(3),
            Instruction::IfCastWithRevealedOrControlledSubtype { skip: 1 },
            Instruction::DamageTargetController(3),
        ],
    ),
    extras: &CardExtras {
        reveal_hand_subtype_or_pay: Some(RevealHandSubtypeCost {
            subtype: "Dragon",
            fallback_generic: 0,
        }),
        cast_controlled_subtype: Some("Dragon"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
