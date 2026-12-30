pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::YourTurn,
                event: &TriggerCondition::SpellCast {
                    relation: CastRelation::Opponent,
                    filter: CastFilter::Any,
                    ordinal: None,
                },
            },
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::NoSpellsCastLastTurn,
                event: &TriggerCondition::EACH_UPKEEP,
            },
            &[Instruction::TransformSource],
        ),
    ],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
