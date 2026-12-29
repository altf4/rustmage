pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::damage(5)]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::DISCARD_RANDOM_CARD),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
