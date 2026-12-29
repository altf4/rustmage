// Direct typed behavior from the complete paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 12),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::ward::<4>(),
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::create_tokens(Card(5335), 4)],
        ),
    ],
    ..CardRules::EMPTY
};
