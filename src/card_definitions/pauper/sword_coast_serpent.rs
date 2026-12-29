pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StaticRuleGrant(
            KeywordGrant::source(Keywords::CANT_BE_BLOCKED)
                .when(StatValue::NoncreatureSpellsCastThisTurn),
        )],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Sword Coast Serpent // Capsizing Wave"),
        adventure_spell: Some(Card(16553)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
