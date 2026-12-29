pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_END_STEP,
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileEachTopPlayUntilControllersNextEndStep],
        },
        TriggeredAbility {
            condition: TriggerCondition::CastFromExile(&TriggerCondition::SpellCastOrLandPlayedBy(
                CastRelation::Any,
            )),
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::create_tokens(Card(5246), 1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
