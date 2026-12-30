pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(ScalingModifier::attached_creature(
                StatValue::SourceCounters(CounterKind::Charge),
                1,
                1,
            )),
            StaticAbilityFragment::AttachmentKeywords(Keywords::VIGILANCE),
        ],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_CREATURE_ENTERS,
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Charge,
            1,
        )],
    )],
    activated: &[ActivatedAbility::equip(generic(3))],
    ..CardRules::EMPTY
};
