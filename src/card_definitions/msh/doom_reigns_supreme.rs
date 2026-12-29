// Complete typed Plan threshold and sacrifice-success reflexive programs.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::enters_you(EntryPredicate::subtypes(&["Villain"])),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
                Instruction::gain_life(1),
                Instruction::put_counters(Subject::Source, CounterKind::Plan, 1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::CounterThresholdCrossed {
                kind: CounterKind::Plan,
                threshold: 5,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::SacrificeSourceOrSkip { skip: 1 },
                Instruction::Reflexive { ability: 2 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::ExileTargetLibraryTopCastFree {
                amount: 5,
                maximum_casts: 2,
            }],
        },
    ],
    ..CardRules::EMPTY
};
