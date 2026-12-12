const GRANTED: Keywords = Keywords::FLYING.union(Keywords::CANT_LOSE_GAME_AND_OPPONENTS_CANT_WIN);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    activated: &ActivatedAbility::reconfigure(generic(5)),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentKeywords(GRANTED)],
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: GRANTED,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
