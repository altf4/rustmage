pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Look at the top seven cards",
                targets: TargetPlan::NONE,
                program: &[Instruction::SelectLibrary(LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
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
                program: &[Instruction::put_group_counters(
                    BattlefieldGroup::ControlledPermanents(&[
                        ControlledPermanentFilter {
                            all_kinds: CREATURE_KIND,
                            ..ControlledPermanentFilter::ANY
                        },
                        ControlledPermanentFilter {
                            subtype: Some("Vehicle"),
                            ..ControlledPermanentFilter::ANY
                        },
                    ]),
                    CounterKind::PlusOne,
                    2,
                )],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
