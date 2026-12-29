// Unwind History prepared face; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            max_mana: 3,
            ..ObjectTarget::OPPONENTS
        })),
        &[Instruction::RETURN_TO_HAND, Instruction::surveil(1)],
    ),
    extras: &CardExtras {
        prepared_identity: Some("@prepare/diviner_of_victory_unwind_history"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
