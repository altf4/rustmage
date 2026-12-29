// Complete Oracle: token status prevents copied ETBs from recursively copying.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfNontokenEnters,
        &[Instruction::copy_tokens_with(
            Subject::Source,
            2,
            CopyExceptions {
                remove_legendary: true,
                ..CopyExceptions::NONE
            },
        )],
    )],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::CountSubtype {
            color: 5,
            subtype: "Halfling",
        },
    )])],
    ..CardRules::EMPTY
};
