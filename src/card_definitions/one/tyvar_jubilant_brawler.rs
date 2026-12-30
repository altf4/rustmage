pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ActivateControlledCreaturesAsHaste],
    }],
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[Instruction::Untap(Subject::Targets)],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[
                Instruction::mill(PlayerSet::Controller, 3),
                Instruction::ChooseGraveyardReturn {
                    maximum: 1,
                    total_mana_value: 2,
                },
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
