const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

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
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            program: &[Instruction::draw(1), Instruction::discard(1)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-3),
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::PhaseOut(Subject::Targets)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-10),
            program: &[
                Instruction::ExtraTurn {
                    power_up_prohibited: false,
                },
                Instruction::ExtraTurn {
                    power_up_prohibited: false,
                },
            ],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
