pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::CREATURE),
        &[Instruction::PreventTargetAttackAndBlockThisTurn],
    )],
    ..CardRules::EMPTY
};
