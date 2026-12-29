pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::nontoken_subtypes(&["Hero"])),
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "Create a 1/1 white Soldier creature token.",
                &[Instruction::create_tokens(Card(5318), 1)],
            ),
            SpellMode::untargeted(
                "Creatures you control get +1/+1 until end of turn.",
                &[Instruction::grow_group(
                    BattlefieldGroup::YOUR_CREATURES,
                    1,
                    1,
                )],
            ),
        ])],
    )],
    ..CardRules::EMPTY
};
