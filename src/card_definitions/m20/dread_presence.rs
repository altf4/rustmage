pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::subtypes(&["Swamp"])),
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "You draw a card and you lose 1 life.",
                &[Instruction::draw(1), Instruction::lose_life(1)],
            ),
            SpellMode {
                text: "This creature deals 2 damage to any target and you gain 2 life.",
                targets: one(TargetRule::Any),
                program: &[Instruction::damage(2), Instruction::gain_life(2)],
            },
        ])],
    )],
    ..CardRules::EMPTY
};
