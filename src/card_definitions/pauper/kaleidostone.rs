pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(5))
        },
        &[Instruction::AddMana(ManaProduction::Fixed([
            1, 1, 1, 1, 1, 0,
        ]))],
    )],
    ..CardRules::EMPTY
};
