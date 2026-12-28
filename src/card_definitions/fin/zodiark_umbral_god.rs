pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::INDESTRUCTIBLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::ChooseHalf {
                kind: EffectChoiceKind::SacrificeCreaturesExceptSubtype("God"),
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SacrificedByAny {
                filter: SacrificeFilter::OTHER_CREATURE,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        },
    ],
    ..CardRules::EMPTY
};
