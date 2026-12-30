pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HASTE,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::Suspect {
            subject: Subject::Source,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::SourceSuspected, 1),
                event: &TriggerCondition::FilteredEntersBatchYou {
                    predicate: EntryPredicate::CreatureWithKeyword(Keywords::NONE),
                    other: true,
                },
            },
            &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::TransferSuspectToEventCreature,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::OTHER_CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(0),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
