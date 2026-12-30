pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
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
            &[Instruction::draw(2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::AnyPlayerCastAtLeastTwoSpellsLastTurn,
                event: &TriggerCondition::EACH_UPKEEP,
            },
            &[Instruction::TransformSource],
        ),
    ],
    ..CardRules::EMPTY
};
