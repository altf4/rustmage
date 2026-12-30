// Whole-card typed Oracle behavior; complete XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::LAND,
            predicate: &TargetPredicate::Nonbasic,
        }),
        &[Instruction::DESTROY],
    ),
    extras: &CardExtras {
        prepared_identity: Some("@prepare/maelstrom_artisan_rocket_volley"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
