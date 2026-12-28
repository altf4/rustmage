pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtDamageToOpponent,
        targets: TargetPlan::NONE,
        program: &[Instruction::Mill(
            PlayerSet::DamagedPlayer,
            MillAmount::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
