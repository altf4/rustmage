pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 5),
    extras: &CardExtras {
        warp: Some(&WarpSpec::fixed(ManaCost {
            generic: 4,
            ..ManaCost::ZERO
        })),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLeaves,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::draw(1),
            Instruction::PutHandPermanent {
                maximum: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
                tapped: true,
            },
        ],
    }],
    ..CardRules::EMPTY
};
