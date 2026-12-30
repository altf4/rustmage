pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::ARTIFACT_OR_ENCHANTMENT),
        program: &[Instruction::DESTROY],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::OPPONENT),
        &[Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(1))],
    )],
    ..CardRules::EMPTY
};
