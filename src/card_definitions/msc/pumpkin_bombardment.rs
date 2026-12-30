pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::damage(3)]),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::BLACK],
        additional_cost: Some(AdditionalCost::DISCARD),
        additional_mana_alternative: Some(generic(2)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
