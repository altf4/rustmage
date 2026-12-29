pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(8)),
        one(TargetRule::PLAYER),
        &[Instruction::affect_group(
            BattlefieldGroup::TARGET_PLAYERS_CREATURES,
            BattlefieldGroupEffect::Tap,
        )],
    )],
    ..CardRules::EMPTY
};
