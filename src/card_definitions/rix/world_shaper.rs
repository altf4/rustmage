// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::attacks(&[
            Instruction::may(1),
            Instruction::mill(PlayerSet::Controller, 3),
        ]),
        TriggeredAbility::dies(&[Instruction::ReturnOwnedGraveyardLandsTapped]),
    ],
    ..CardRules::EMPTY
};
