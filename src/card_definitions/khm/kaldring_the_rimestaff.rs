pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::SNOW_PERMANENT_IN_YOUR_GRAVEYARD),
        &[Instruction::GrantTargetedGraveyardPlayTapped],
    )],
    ..CardRules::EMPTY
};
