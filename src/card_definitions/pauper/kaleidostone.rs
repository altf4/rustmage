pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(5)).with_self_sacrifice(),
        &[Instruction::AddMana(ManaProduction::Fixed([
            1, 1, 1, 1, 1, 0,
        ]))],
    )],
    ..CardRules::EMPTY
};
