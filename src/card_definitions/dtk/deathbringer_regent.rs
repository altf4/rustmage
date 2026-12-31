pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEntersIfCastFromOwnHand,
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    other: true,
                    ..CountFilter::battlefield(CastRelation::Any, CREATURE_KIND)
                }),
                5,
            ),
        },
        &[Instruction::affect_group(
            BattlefieldGroup::OTHER_CREATURES,
            BattlefieldGroupEffect::Destroy,
        )],
    )],
    ..CardRules::EMPTY
};
