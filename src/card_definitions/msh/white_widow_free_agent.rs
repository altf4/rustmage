pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode {
            text: "Put a +1/+1 counter on each of up to two target creatures.",
            targets: TargetPlan::up_to(2, TargetRule::CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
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
