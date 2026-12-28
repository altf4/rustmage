pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HASTE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::Suspect {
                subject: Subject::Source,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::Expression {
                    value: StatValue::SourceSuspected,
                    minimum: Some(1),
                    maximum: None,
                },
                event: &TriggerCondition::FilteredEntersBatchYou {
                    predicate: EntryPredicate::CreatureWithKeyword(Keywords::NONE),
                    other: true,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::TransferSuspectToEventCreature,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::OTHER_CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(0),
            }],
        },
    ],
    ..CardRules::EMPTY
};
