pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(5)).with_self_sacrifice(),
        one(TargetRule::Any),
        &[Instruction::damage(3)],
    )],
    ..CardRules::EMPTY
};
