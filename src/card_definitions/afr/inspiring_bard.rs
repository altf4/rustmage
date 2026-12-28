pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Bardic Inspiration",
                targets: one(TargetRule::Creature),
                program: &[Instruction::grow(Subject::Targets, 2, 2)],
            },
            SpellMode {
                text: "Song of Rest",
                targets: TargetPlan::NONE,
                program: &[Instruction::gain_life(3)],
            },
        ])],
    }],

    ..CardRules::EMPTY
};
