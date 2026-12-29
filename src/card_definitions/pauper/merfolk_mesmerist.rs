pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::BLUE),
        one(TargetRule::PLAYER),
        &[Instruction::mill(PlayerSet::Targeted, 2)],
    )],
    ..CardRules::EMPTY
};
