pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Opponent loses life",
                targets: TargetPlan::NONE,
                program: &[Instruction::LoseLife(
                    PlayerSet::Opponent,
                    AmountValue::Stat(StatValue::LargestControlledCreatureTypeGroup),
                )],
            },
            SpellMode {
                text: "Gain life",
                targets: TargetPlan::NONE,
                program: &[Instruction::GainLife(
                    PlayerSet::Controller,
                    AmountValue::Stat(StatValue::LargestControlledCreatureTypeGroup),
                )],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
