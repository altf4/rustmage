pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
            condition: StatValue::NoncreatureSpellsCastThisTurn,
            keywords: Keywords::CANT_BE_BLOCKED,
        }],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Sword Coast Serpent // Capsizing Wave"),
        adventure_spell: Some(Card(16553)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
