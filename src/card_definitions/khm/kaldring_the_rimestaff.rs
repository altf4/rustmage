const SNOW_GRAVE: TargetRule = TargetRule::Filtered {
    base: &TargetRule::in_your_graveyard(
        CREATURE_KIND
            | LAND_KIND
            | ARTIFACT_KIND
            | ENCHANTMENT_KIND
            | PLANESWALKER_KIND
            | KINDRED_KIND,
    ),
    predicate: &TargetPredicate::Snow,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(SNOW_GRAVE),
        &[Instruction::GrantTargetedGraveyardPlayTapped],
    )],
    ..CardRules::EMPTY
};
