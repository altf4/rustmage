pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),

    keywords: Keywords::DEFENDER.union(Keywords::FLYING),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersIfCastWithRevealedOrControlledSubtype,
        &[Instruction::draw(1)],
    )],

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
