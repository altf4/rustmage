pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    extras: &CardExtras {
        warp: Some(&WarpSpec::fixed(ManaCost::with_symbols(
            1,
            &[ChoiceColor::White],
        ))),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::WithoutSubtype("Assassin"),
            },
        ),
        program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
    }],
    ..CardRules::EMPTY
};
