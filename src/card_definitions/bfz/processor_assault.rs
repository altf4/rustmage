pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::damage(5)]),
    extras: &CardExtras {
        devoid: true,
        additional_cost: Some(AdditionalCost::PROCESS_EXILED),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
