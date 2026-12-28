pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility::TRAINING,
        TriggeredAbility {
            condition: TriggerCondition::OncePerTurn(
                &TriggerCondition::CounterBatchOnControlledSubtype {
                    kind: CounterKind::PlusOne,
                    subtype: "Human",
                },
            ),
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
    ],
    ..CardRules::EMPTY
};
