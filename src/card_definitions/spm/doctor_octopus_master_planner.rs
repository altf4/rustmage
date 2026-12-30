pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 8),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter::OTHER_YOURS.with_subtype("Villain")],
                stats: Stats {
                    power: 2,
                    toughness: 2,
                },
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::MaximumHandSize(8)],
        },
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_most(StatValue::ControllerHandSize, 7),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::ControllerHandDeficit(8),
        )],
    )],
    ..CardRules::EMPTY
};
