// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardsLeaveGraveyard(0),
        &[
            Instruction::damage_players(PlayerSet::Opponent, 1),
            Instruction::gain_life(1),
        ],
    )],
    activated: &[ActivatedAbility::tap(&[
        Instruction::mill(PlayerSet::Controller, 1),
        Instruction::GrantMilledPlay,
    ])],
    ..CardRules::EMPTY
};
