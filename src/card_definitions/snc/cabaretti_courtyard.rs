pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::SacrificeSourceOrSkip { skip: 1 },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::search(SearchSpec::to_battlefield(
                    SearchFilter::AllOf(&[
                        SearchFilter::BasicLand,
                        SearchFilter::AnyOf(&[
                            SearchFilter::Subtype("Mountain"),
                            SearchFilter::Subtype("Forest"),
                            SearchFilter::Subtype("Plains"),
                        ]),
                    ]),
                    1,
                    true,
                )),
                Instruction::gain_life(1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
