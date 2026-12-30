// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::SourceOr(&EntryPredicate::subtypes(&[
            "Ally",
        ]))),
        &[
            Instruction::gain_life(1),
            Instruction::IfThisAbilityResolutionNumber { number: 2, skip: 1 },
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
