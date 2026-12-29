// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::damage_group(
            BattlefieldGroup::CREATURES,
            AmountValue::Fixed(2),
        )],
    ),
    extras: &CardExtras {
        sneak_costs: &[ManaCost::with_symbols(0, &[ChoiceColor::Red])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
