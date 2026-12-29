const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::WinInsteadOfEmptyLibraryDraw],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            targets: one(TargetRule::PLAYER),
            program: &[
                Instruction::mill(PlayerSet::Targeted, 2),
                Instruction::draw(1),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-8),
            program: &[Instruction::draw(7), Instruction::WinIfLibraryEmpty],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
