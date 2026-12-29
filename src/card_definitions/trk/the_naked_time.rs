// Complete Oracle and pinned TheNakedTime.java reviewed. Chapter II registers
// a source-independent entry callback for the rest of the current turn.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::AllOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Mountain")]),
                1,
                true,
            ))],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::CreatureEntry,
                ability: 3,
                once: false,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::sacrifice(
                PlayerSet::Controller,
                SacrificeFilter::LAND,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[
                Instruction::put_counters(Subject::Entering, CounterKind::PlusOne, 1),
                Instruction::GrantKeywords {
                    subject: Subject::Entering,
                    keywords: Keywords::HASTE,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
