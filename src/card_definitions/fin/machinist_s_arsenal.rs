pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::JobSelect {
        token: Card(5328),
    }])],
    activated: &[ActivatedAbility::equip(generic(4))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedSubtype("Artificer"),
            StaticAbilityFragment::ScalingModifier(ScalingModifier::attached_creature(
                StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
                2,
                2,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
