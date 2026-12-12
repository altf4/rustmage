pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfOrOtherControlledSubtypeDies("Dragon"),
        targets: TargetPlan::NONE,
        program: &[Instruction::CastOwnedCounteredExileFree {
            counter: CounterKind::Hatching,
            spell_kinds: 1,
        }],
    }],
    ..CardRules::EMPTY
};
