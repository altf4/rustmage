// Direct typed behavior from the paired Oracle and pinned XMage sources.
const BASIC: SearchSpec = SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::SearchScaled {
                spec: BASIC,
                maximum: AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 0,
                    exclude: 0,
                    subtype: Some("Shrine"),
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Shrine"])),
            targets: TargetPlan::NONE,
            program: &[Instruction::search(BASIC)],
        },
    ],
    ..CardRules::EMPTY
};
