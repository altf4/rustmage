const ELEMENTAL: &[Instruction] = &[Instruction::create_tokens(Card(20090), 1)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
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
            ELEMENTAL,
        ),
        TriggeredAbility::untargeted(TriggerCondition::SelfDies, ELEMENTAL),
    ],
    ..CardRules::EMPTY
};
