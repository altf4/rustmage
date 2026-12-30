const CONTROLLED_GATES: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Gate"),
    ..CountFilter::controlled(0)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::VIGILANCE.union(Keywords::MENACE)),
            StaticAbilityFragment::ScalingModifier(ScalingModifier::attached_creature(
                CONTROLLED_GATES,
                1,
                0,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
