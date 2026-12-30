// Oracle and pinned XMage evidence are recorded in the paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_FIRST_MAIN,
            &[
                Instruction::If {
                    guard: StepGuard::at_least(StatValue::ControllerHandSize, 1),
                    skip: 2,
                },
                Instruction::discard(1),
                Instruction::draw(1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::PlayFromOutsideOwnHand(&TriggerCondition::SpellCastOrLandPlayed),
            &[Instruction::damage_players(PlayerSet::Opponent, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
