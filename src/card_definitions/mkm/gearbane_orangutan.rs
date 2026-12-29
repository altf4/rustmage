pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Destroy up to one target artifact.",
                targets: TargetPlan::up_to(1, TargetRule::ARTIFACT),
                program: &[Instruction::DESTROY],
            },
            SpellMode {
                text: "Sacrifice an artifact to put two +1/+1 counters on this creature.",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::ChooseObjects {
                        kind: EffectChoiceKind::SacrificeAsCost,
                        players: PlayerSet::Controller,
                        filter: SacrificeFilter::ARTIFACT,
                        amount: AmountValue::Fixed(1),
                        optional_skip: None,
                    },
                    Instruction::IfAmountAtLeast {
                        value: AmountValue::MovedCount,
                        minimum: 1,
                        skip: 1,
                    },
                    Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
                ],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
