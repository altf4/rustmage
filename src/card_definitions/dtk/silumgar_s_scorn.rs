pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::IfCastWithRevealedOrControlledSubtype { skip: 2 },
            Instruction::Counter,
            Instruction::Skip(1),
            Instruction::counter_unless_pay::<1>(CounterSubject::Targets),
        ],
    ),

    extras: &CardExtras {
        cast_controlled_subtype: Some("Dragon"),
        reveal_hand_subtype_or_pay: Some(RevealHandSubtypeCost {
            subtype: "Dragon",
            fallback_generic: 0,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
