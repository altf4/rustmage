pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        0,
        &[ChoiceColor::Blue],
    ))],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::may(3),
            Instruction::draw(1),
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::Stat(StatValue::Not(&StatValue::SourceEnteredThisTurn)),
                minimum: 1,
                skip: 1,
            },
            Instruction::discard(1),
        ],
    )],
    ..CardRules::EMPTY
};
