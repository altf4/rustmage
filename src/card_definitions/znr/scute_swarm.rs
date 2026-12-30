const INSECT: Card = Card::from_catalogue_id(5249);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
                minimum: 6,
                skip: 2,
            },
            Instruction::copy_tokens(Subject::Source, 1),
            Instruction::Skip(1),
            Instruction::create_tokens(INSECT, 1),
        ],
    )],
    ..CardRules::EMPTY
};
