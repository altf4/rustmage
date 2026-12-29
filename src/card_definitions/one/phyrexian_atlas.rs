pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesTapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(
            PlayerSet::OpponentPoisonAtLeast(3),
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
