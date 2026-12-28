pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtDamage,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Each player loses 1 life.",
                targets: TargetPlan::NONE,
                program: &[Instruction::LoseLife(
                    PlayerSet::Each,
                    AmountValue::Fixed(1),
                )],
            },
            SpellMode {
                text: "Each player gains 1 life.",
                targets: TargetPlan::NONE,
                program: &[Instruction::GainLife(
                    PlayerSet::Each,
                    AmountValue::Fixed(1),
                )],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
