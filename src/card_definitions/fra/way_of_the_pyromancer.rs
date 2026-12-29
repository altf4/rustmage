// Gated typed behavior; shared loyalty grants require full integration validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::EnsureJaceToken,
        Instruction::EmpowerJace(AmountValue::Fixed(2)),
    ])],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledPlaneswalkerActivation(0)],
    }],
    activated: &[ActivatedAbility::loyalty(
        1,
        TargetPlan::NONE,
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Red,
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
