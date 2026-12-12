pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Look at the top seven cards",
                targets: TargetPlan::NONE,
                program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        look: 7,
                        count: LibrarySelectionCount::ManaValueBudget {
                            maximum_cards: 7,
                            maximum_total: 4,
                        },
                        filter: LibrarySelectionFilter::NonlandPermanent,
                        optional: true,
                        reveal: false,
                        remainder: LibraryRemainder::BottomRandom,
                    },
                    look: LibraryLook::Fixed(7),
                    destination: LibraryPickDestination::Battlefield,
                    public: false,
                    maximum_mana_value: None,
                })],
            },
            SpellMode {
                text: "Put two +1/+1 counters on your creatures and Vehicles",
                targets: TargetPlan::NONE,
                program: &[Instruction::ChangeControlledPermanentGroupCounters {
                    filters: &[
                        ControlledPermanentFilter {
                            all_kinds: 1,
                            ..ControlledPermanentFilter::ANY
                        },
                        ControlledPermanentFilter {
                            subtype: Some("Vehicle"),
                            ..ControlledPermanentFilter::ANY
                        },
                    ],
                    effect: PermanentGroupCounters::Add {
                        kind: CounterKind::PlusOne,
                        amount: 2,
                    },
                }],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
