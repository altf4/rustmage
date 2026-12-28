// Whole-card typed Oracle behavior; complete XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card(5302), 1)],
    ),
    extras: &CardExtras {
        prepared_identity: Some("@prepare/goblin_glasswright_craft_with_pride"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
