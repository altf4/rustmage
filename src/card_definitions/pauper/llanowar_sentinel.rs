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
            Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::Name("Llanowar Sentinel"),
                1,
                false,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
