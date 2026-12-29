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
        ActivatedAbility::loyalty(
            1,
            one(TargetRule::PLAYER),
            &[
                Instruction::mill(PlayerSet::Targeted, 2),
                Instruction::draw(1),
            ],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[Instruction::draw(7), Instruction::WinIfLibraryEmpty],
        ),
    ],
    ..CardRules::EMPTY
};
