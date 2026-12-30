pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::loyalty(
        -1,
        one(TargetRule::PLAYER),
        &[
            Instruction::mill(PlayerSet::Targeted, 4),
            Instruction::ExileGraveyard(PlayerSet::Opponent),
        ],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentOwnLibrarySearchProhibited],
    }],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
