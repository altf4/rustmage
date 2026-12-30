pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::in_your_graveyard(PERMANENT_KINDS)),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::CardsLeaveGraveyard(0)),
            &[Instruction::create_tokens(Card::from_catalogue_id(6011), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
