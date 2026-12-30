pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::create_tokens(Card::from_catalogue_id(5342), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::WHITE).with_self_sacrifice(),
        &[Instruction::schedule_next(TriggerStep::End, 0)],
    )],
    ..CardRules::EMPTY
};
