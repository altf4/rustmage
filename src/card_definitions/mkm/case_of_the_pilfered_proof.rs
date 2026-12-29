// Direct typed behavior from the pinned Oracle and XMage sources.
const EXTRA_CLUE: ReplacementSpec = ReplacementSpec::AddToken(Card::from_catalogue_id(5296));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::FilteredEntersOrTurnsFaceUpYou {
                entry: EntryPredicate::subtypes(&["Detective"]),
                other_on_entry: false,
                face_up_subtype: "Detective",
            },
            &[Instruction::put_counters(
                Subject::Event,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::YOUR_END_STEP,
                guard: StepGuard::SourceUnsolved(&StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Detective"),
                        ..CountFilter::controlled(0)
                    }),
                    3,
                )),
            },
            &[Instruction::SolveSource],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, EXTRA_CLUE)],
    }],
    extras: &CardExtras {
        solved_static_groups: &[2],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
