pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: false,
            filter: CastFilter::PermanentAdventure,
            amount: SpellReductionAmount::Fixed(1),
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        })],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Beluna Grandsquall // Seek Thrills"),
        adventure_spell: Some(Card(5184)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
