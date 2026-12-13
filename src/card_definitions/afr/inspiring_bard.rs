pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Bardic Inspiration",
                targets: one(TargetRule::Creature),
                program: &[Instruction::Grow {
                    subject: Subject::Targets,
                    power: 2,
                    toughness: 2,
                }],
            },
            SpellMode {
                text: "Song of Rest",
                targets: TargetPlan::NONE,
                program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
            },
        ])],
    }],

    ..CardRules::EMPTY
};
