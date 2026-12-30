pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCastOrLandPlayed,
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_END_STEP,
            &[Instruction::SetPlayersLife {
                players: PlayerSet::Controller,
                value: ResolvedStatValue::StartingLifeFraction(LifeFraction::HalfRoundedUp),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
