pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 5),
    extras: &CardExtras {
        warp: Some(&WarpSpec::fixed(generic(4))),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfLeaves,
        &[
            Instruction::draw(1),
            Instruction::PutHandPermanent {
                maximum: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
                tapped: true,
            },
        ],
    )],
    ..CardRules::EMPTY
};
