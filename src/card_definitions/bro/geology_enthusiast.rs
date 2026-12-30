pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::create_tapped_tokens(Card(6972), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(6)),
        &[
            Instruction::draw(1),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    )],
    ..CardRules::EMPTY
};
