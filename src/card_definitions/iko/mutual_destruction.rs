pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::DESTROY]),
    extras: &CardExtras {
        self_cast_timing: Some(SelfCastTiming::FlashWhileControlKeyword(Keywords::FLASH)),
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
