pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP.with_self_sacrifice(),
        one(TargetRule::PLAYER),
        &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
    )],
    ..CardRules::EMPTY
};
