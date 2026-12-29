pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana_and_tap(ManaCost::WHITE)
        },
        one(TargetRule::CREATURE),
        &[Instruction::PreventTargetAttackThisTurn],
    )],
    ..CardRules::EMPTY
};
