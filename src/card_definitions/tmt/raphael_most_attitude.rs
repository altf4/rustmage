// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
            &[
                Instruction::may(1),
                Instruction::ExileControllerLibraryTopLinked(1),
            ],
        ),
        TriggeredAbility::attacks(&[Instruction::GrantLinkedExilePlay]),
    ],
    ..CardRules::EMPTY
};
