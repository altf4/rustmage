pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Put a +1/+1 counter on this creature.",
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        SpellMode {
            text: "Return target artifact or enchantment card from your graveyard to your hand.",
            targets: one(TargetRule::in_your_graveyard(
                ARTIFACT_KIND | ENCHANTMENT_KIND,
            )),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ])])],
    ..CardRules::EMPTY
};
