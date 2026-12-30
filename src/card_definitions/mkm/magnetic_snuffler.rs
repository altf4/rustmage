pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(ARTIFACT_KIND),
                predicate: &TargetPredicate::Subtype("Equipment"),
            }),
            program: &[Instruction::ReturnGraveyardEquipmentAttachedToSource],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Sacrificed {
                filter: SacrificeFilter::ARTIFACT,
                own_turn: false,
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
