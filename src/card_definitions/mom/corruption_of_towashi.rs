pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::CreateTokensEnteringWithCounters {
            token: Card::from_catalogue_id(6068),
            amount: 1,
            kind: CounterKind::PlusOne,
            counters: AmountValue::Fixed(4),
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::ControlledPermanentTransformsOrEntersTransformed,
            &[
                Instruction::IfOptionalAbilityUnused { skip: 3 },
                Instruction::may(2),
                Instruction::RecordOncePerTurn,
                Instruction::draw(1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
