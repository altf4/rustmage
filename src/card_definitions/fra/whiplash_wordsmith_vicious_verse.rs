// Direct typed rules from pinned Oracle and XMage; gated pending tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::FLYING.union(Keywords::HASTE))
                .when(StatValue::OpponentNoncombatDamageThisTurn),
        )],
    }],
    extras: &CardExtras {
        enters_prepared: true,
        prepared_spell: Some(Card(5449)),
        cost_alternatives: &[ManaCost::with_symbols(3, &[ChoiceColor::Red])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
