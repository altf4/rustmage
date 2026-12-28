pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::damage(5)]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::DISCARD),
        additional_mana_alternative: Some(generic(5)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
