pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SourceLoyaltyAtInstantSpeed],
    }],
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::draw(1), Instruction::discard(1)],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::OPPOSING_CREATURE),
            &[Instruction::PhaseOut(Subject::Targets)],
        ),
        ActivatedAbility::loyalty(
            -10,
            TargetPlan::NONE,
            &[
                Instruction::ExtraTurn {
                    power_up_prohibited: false,
                },
                Instruction::ExtraTurn {
                    power_up_prohibited: false,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
