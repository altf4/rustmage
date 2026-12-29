pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::CANT_BLOCK,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::CommittedCrime,
        },
        &[
            Instruction::MayPayMana {
                cost: ManaCost::with_symbols(0, &[ChoiceColor::Black]),
                skip: 1,
            },
            Instruction::ReturnSource(ReturnSpec::OWNER),
        ],
    )],
    ..CardRules::EMPTY
};
