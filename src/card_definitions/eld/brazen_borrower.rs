pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CanBlockOnlyFlying],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Brazen Borrower // Petty Theft"),
        adventure_spell: Some(Card::from_catalogue_id(10397)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
