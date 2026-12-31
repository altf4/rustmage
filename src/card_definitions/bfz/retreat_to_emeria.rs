pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "Create a 1/1 white Kor Ally creature token.",
                &[Instruction::create_tokens(Card(18372), 1)],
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
