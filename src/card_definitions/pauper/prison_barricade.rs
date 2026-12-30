pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::DEFENDER,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackWithoutDefenderWhen(
            StepGuard::SourceEnteredKicked(true),
        )],
    }],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::White])),
        kicked_entry_counters: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
