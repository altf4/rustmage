pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP.with_self_sacrifice(),
        one(TargetRule::CREATURE),
        &[Instruction::PreventNextControllerUntap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
