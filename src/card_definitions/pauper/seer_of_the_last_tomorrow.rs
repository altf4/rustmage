pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana_and_tap(ManaCost::BLUE)
        },
        one(TargetRule::PLAYER),
        &[Instruction::mill(PlayerSet::Targeted, 3)],
    )],
    ..CardRules::EMPTY
};
