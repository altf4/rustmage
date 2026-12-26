pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SubtypeEntersYou("Swamp"),
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "You draw a card and you lose 1 life.",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::Draw(PlayerSet::Controller, 1),
                    Instruction::LoseLife(PlayerSet::Controller, 1),
                ],
            },
            SpellMode {
                text: "This creature deals 2 damage to any target and you gain 2 life.",
                targets: one(TargetRule::Any),
                program: &[
                    Instruction::Damage(2),
                    Instruction::GainLife(PlayerSet::Controller, 2),
                ],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
