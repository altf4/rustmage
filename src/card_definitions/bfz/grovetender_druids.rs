pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::SourceOr(&EntryPredicate::subtypes(&[
            "Ally",
        ]))),
        &[
            Instruction::may_pay_generic::<1>(1),
            Instruction::create_tokens(Card(18693), 1),
        ],
    )],
    ..CardRules::EMPTY
};
