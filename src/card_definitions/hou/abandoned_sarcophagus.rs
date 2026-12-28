pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastCyclingSpellsFromGraveyard],
    }],
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileControllerGraveyardCyclingCards),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
