pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        3,
        &[ChoiceColor::Green],
    ))],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: one(TargetRule::in_your_graveyard(PERMANENT_KINDS)),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
