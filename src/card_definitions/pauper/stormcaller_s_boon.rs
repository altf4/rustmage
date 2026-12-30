pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::CASCADE],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO.with_self_sacrifice(),
        &[Instruction::grant_group(
            BattlefieldGroup::YOUR_CREATURES,
            Keywords::FLYING,
        )],
    )],
    ..CardRules::EMPTY
};
