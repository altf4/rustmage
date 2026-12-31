pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(4)]),

    extras: &CardExtras {
        cast_controlled_subtype: Some("Dragon"),
        reveal_hand_subtype_or_pay: Some(RevealHandSubtypeCost {
            subtype: "Dragon",
            fallback_generic: 0,
        }),
        uncounterable_if_cast_with_revealed_or_controlled_subtype: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
