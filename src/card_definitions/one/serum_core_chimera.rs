pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Oil,
                1,
            )],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::damage(3)],
        },
    ],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                remove: Some((Some(CounterKind::Oil), 3)),
                ..ActivationCost::ZERO
            },
            &[
                Instruction::draw(1),
                Instruction::MayDiscardOneNonlandReflexive(1),
            ],
        )
    }],
    ..CardRules::EMPTY
};
