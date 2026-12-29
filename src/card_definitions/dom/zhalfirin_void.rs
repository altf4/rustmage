const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility {
        cost: ActivationCost::TAP,
        program: &[Instruction::AddMana(ManaProduction::colorless(1))],
        ..ABILITY
    }],
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(1)])],
    ..CardRules::EMPTY
};
