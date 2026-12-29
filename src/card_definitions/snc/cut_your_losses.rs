pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::Mill(
            PlayerSet::Targeted,
            MillAmount::HalfLibraryRoundedDown,
        )],
    ),
    extras: &CardExtras {
        casualty: Some(CasualtySpec::Fixed(2)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
