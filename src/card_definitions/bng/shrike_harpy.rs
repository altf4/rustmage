pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        tribute: Some(2),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersTributeUnpaid,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::sacrifice(
            PlayerSet::Targeted,
            SacrificeFilter::CREATURE,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
