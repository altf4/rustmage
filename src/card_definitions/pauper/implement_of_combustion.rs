pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::dies(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::RED).with_self_sacrifice(),
        one(TargetRule::Union(&[
            TargetRule::PLAYER,
            TargetRule::PLANESWALKER,
        ])),
        &[Instruction::damage(1)],
    )],
    ..CardRules::EMPTY
};
