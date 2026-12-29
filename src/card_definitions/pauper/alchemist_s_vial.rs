pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(1)).with_self_sacrifice(),
        one(TargetRule::CREATURE),
        &[Instruction::PreventTargetAttackAndBlockThisTurn],
    )],
    ..CardRules::EMPTY
};
