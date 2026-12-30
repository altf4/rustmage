pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(8)),
        &[Instruction::grow_group(
            BattlefieldGroup::YOUR_CREATURES,
            3,
            0,
        )],
    )],
    ..CardRules::EMPTY
};
