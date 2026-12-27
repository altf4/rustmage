pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    generic: 1,
                    colored: [0, 0, 0, 0, 1, 0],
                },
                skip: 1,
            },
            Instruction::Search(SearchSpec {
                filter: SearchFilter::Name("Llanowar Sentinel"),
                maximum: 1,
                destination: SearchDestination::Battlefield,
                tapped: false,
                reveal: false,
            }),
        ],
    }],
    ..CardRules::EMPTY
};
