pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::InstantSorcery,
                ordinal: None,
            },
            &[Instruction::create_tokens(Card(8111), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::YOUR_UPKEEP,
                guard: StepGuard::at_least(
                    StatValue::Tokens(CountFilter::controlled(CREATURE_KIND)),
                    3,
                ),
            },
            &[Instruction::may(1), Instruction::TransformSource],
        ),
    ],
    ..CardRules::EMPTY
};
