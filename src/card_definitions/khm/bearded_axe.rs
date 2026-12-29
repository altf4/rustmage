const fn controlled(subtype: &'static str) -> CountFilter {
    CountFilter {
        zone: CountZone::Battlefield,
        relation: CastRelation::You,
        kind: 0,
        exclude: 0,
        subtype: Some(subtype),
        other: false,
        basic: false,
        cards_only: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::attached_creature(
                StatValue::CountUnion(&[
                    controlled("Dwarf"),
                    controlled("Equipment"),
                    controlled("Vehicle"),
                ]),
                1,
                1,
            ),
        )],
    }],
    ..CardRules::EMPTY
};
