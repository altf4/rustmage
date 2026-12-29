pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(2)),
        &[Instruction::grow_group(BattlefieldGroup::CREATURES, -1, 0)],
    )],
    ..CardRules::EMPTY
};
