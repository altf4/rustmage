pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::CASCADE],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::grant_group(
            BattlefieldGroup::YOUR_CREATURES,
            Keywords::FLYING,
        )],
    )],
    ..CardRules::EMPTY
};
