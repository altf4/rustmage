pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::May { skip: 1 },
                Instruction::search(SearchSpec {
                    filter: SearchFilter::Subtype("Vampire"),
                    maximum: 1,
                    destination: SearchDestination::Top,
                    tapped: false,
                    reveal: true,
                }),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Vampire"])),
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, 1, 1)],
        },
    ],
    ..CardRules::EMPTY
};
